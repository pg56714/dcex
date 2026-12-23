//! Offline route coverage for every Binance REST dispatch name.
//!
//! Each case sends one dispatch name through `public_request` / `private_request`
//! against a local recording server and asserts the HTTP method and path that
//! reach the wire match the official Binance API documentation.

use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use super::super::client::BinanceClient;
use crate::http::block_on;

#[derive(Clone, Copy)]
enum Kind {
    Public,
    Private,
}

struct Case {
    kind: Kind,
    name: &'static str,
    params: &'static [(&'static str, &'static str)],
    method: &'static str,
    path: &'static str,
}

const fn public(
    name: &'static str,
    params: &'static [(&'static str, &'static str)],
    method: &'static str,
    path: &'static str,
) -> Case {
    Case {
        kind: Kind::Public,
        name,
        params,
        method,
        path,
    }
}

const fn private(
    name: &'static str,
    params: &'static [(&'static str, &'static str)],
    method: &'static str,
    path: &'static str,
) -> Case {
    Case {
        kind: Kind::Private,
        name,
        params,
        method,
        path,
    }
}

/// Reads one request: its head, then as many body bytes as `Content-Length` announces.
fn read_request(stream: &mut std::net::TcpStream) -> String {
    let mut data = Vec::new();
    let mut buffer = [0u8; 8192];
    loop {
        let size = stream.read(&mut buffer).unwrap_or(0);
        if size == 0 {
            break;
        }
        data.extend_from_slice(&buffer[..size]);
        let Some(head) = data.windows(4).position(|window| window == b"\r\n\r\n") else {
            continue;
        };
        let length = String::from_utf8_lossy(&data[..head])
            .lines()
            .filter_map(|line| line.split_once(':'))
            .find(|(name, _)| name.trim().eq_ignore_ascii_case("content-length"))
            .and_then(|(_, value)| value.trim().parse::<usize>().ok())
            .unwrap_or(0);
        if data.len() >= head + 4 + length {
            break;
        }
    }
    String::from_utf8_lossy(&data).into_owned()
}

/// Accepts every connection until stopped and records each request: line, headers and body.
fn multi_request_server() -> (String, Arc<AtomicBool>, JoinHandle<Vec<String>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let address = listener.local_addr().expect("address");
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let handle = thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut lines = Vec::new();
        loop {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    stream.set_nonblocking(false).expect("blocking stream");
                    stream
                        .set_read_timeout(Some(Duration::from_secs(10)))
                        .expect("read timeout");
                    let request = read_request(&mut stream);
                    if !request.is_empty() {
                        lines.push(request.clone());
                    }
                    let batch = request.lines().next().is_some_and(|line| {
                        line.contains("/fapi/v1/batchOrders")
                            || line.contains("/dapi/v1/batchOrders")
                            || line.contains("/eapi/v1/batchOrders")
                    });
                    let body = if batch {
                        r#"[{"orderId":1}]"#
                    } else {
                        r#"{"serverTime":1700000000000,"listenKey":"test-listen-key"}"#
                    };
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
                        return lines;
                    }
                    thread::sleep(Duration::from_millis(2));
                }
                Err(error) => panic!("accept failed: {error}"),
            }
        }
    });
    (format!("http://{address}"), stop, handle)
}

fn is_time_sync(line: &str) -> bool {
    [
        "GET /api/v3/time ",
        "GET /fapi/v1/time ",
        "GET /dapi/v1/time ",
        "GET /eapi/v1/time ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

fn run_case(case: &Case) -> Result<String, String> {
    run_case_with(case, None)
}

/// Sends one case, through `table` when given, and returns its full non-time request.
fn run_case_with(
    case: &Case,
    table: Option<crate::product_table::ProductTable>,
) -> Result<String, String> {
    let (base_url, stop, handle) = multi_request_server();
    let mut client = BinanceClient::with_all_base_urls(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        Duration::from_secs(10),
        base_url.clone(),
        base_url.clone(),
        base_url.clone(),
    )
    .expect("client")
    .with_portfolio_margin_base_url(base_url.clone())
    .with_coin_futures_base_url(base_url);
    if let Some(table) = table {
        client = client.with_product_table(table);
    }
    let params: Vec<(String, String)> = case
        .params
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    let kind = case.kind;
    let name = case.name;
    let result = block_on(async move {
        match kind {
            Kind::Public => client.public_request(name, params).await,
            Kind::Private => client.private_request(name, params).await,
        }
    });
    stop.store(true, Ordering::SeqCst);
    let lines = handle.join().expect("server thread");
    if let Err(error) = result {
        return Err(format!("{name}: request failed: {error} (wire: {lines:?})"));
    }
    let expects_time = is_time_sync(&format!("{} {} ", case.method, case.path));
    let requests: Vec<&String> = lines
        .iter()
        .filter(|line| expects_time || !is_time_sync(line))
        .collect();
    let [line] = requests.as_slice() else {
        return Err(format!(
            "{name}: expected exactly one non-time request, got {lines:?}"
        ));
    };
    let expected_query = format!("{} {}?", case.method, case.path);
    let expected_bare = format!("{} {} ", case.method, case.path);
    if line.starts_with(&expected_query) || line.starts_with(&expected_bare) {
        Ok((*line).clone())
    } else {
        Err(format!(
            "{name}: expected `{} {}`, wire was `{line}`",
            case.method, case.path
        ))
    }
}

/// The full request a case sends: request line, headers and body.
fn capture(case: &Case) -> String {
    run_case(case).unwrap_or_else(|error| panic!("{error}"))
}

fn assert_cases(cases: &[Case]) {
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|case| run_case(case).err())
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} Binance route(s) failed:\n{}",
        failures.len(),
        cases.len(),
        failures.join("\n")
    );
}

const SPOT: &str = "BTC-USDT-SPOT";
const SWAP: &str = "BTC-USDT-SWAP";

#[test]
fn spot_and_usdm_market_data_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_server_time",
            &[("market_type", "spot")],
            "GET",
            "/api/v3/time",
        ),
        public("get_spot_exchange_info", &[], "GET", "/api/v3/exchangeInfo"),
        public(
            "get_spot_orderbook",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/depth",
        ),
        public(
            "get_spot_trades",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/trades",
        ),
        public(
            "get_spot_price",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/ticker/price",
        ),
        public(
            "get_klines",
            &[("product_symbol", SPOT), ("interval", "1m")],
            "GET",
            "/api/v3/klines",
        ),
        public(
            "get_klines",
            &[("product_symbol", SWAP), ("interval", "1m")],
            "GET",
            "/fapi/v1/klines",
        ),
        public(
            "get_futures_exchange_info",
            &[],
            "GET",
            "/fapi/v1/exchangeInfo",
        ),
        public(
            "get_futures_orderbook",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/depth",
        ),
        public(
            "get_futures_ticker",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/ticker/bookTicker",
        ),
        public(
            "get_futures_premium_index",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/premiumIndex",
        ),
        public(
            "get_futures_funding_rate",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/fundingRate",
        ),
        public(
            "get_futures_open_interest",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/openInterest",
        ),
        public(
            "get_futures_open_interest_history",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/openInterestHist",
        ),
        public(
            "get_futures_global_long_short_account_ratio",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/globalLongShortAccountRatio",
        ),
        public(
            "get_futures_top_long_short_account_ratio",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/topLongShortAccountRatio",
        ),
        public(
            "get_futures_top_long_short_position_ratio",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/topLongShortPositionRatio",
        ),
        public(
            "get_futures_taker_buy_sell_volume",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/takerlongshortRatio",
        ),
        public(
            "get_futures_basis",
            &[("product_symbol", SWAP)],
            "GET",
            "/futures/data/basis",
        ),
    ]);
}

#[test]
fn spot_and_usdm_trading_routes_match_official_paths() {
    assert_cases(&[
        private(
            "set_leverage",
            &[("product_symbol", SWAP), ("leverage", "5")],
            "POST",
            "/fapi/v1/leverage",
        ),
        private(
            "place_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("price", "100"),
                ("timeInForce", "GTC"),
            ],
            "POST",
            "/api/v3/order",
        ),
        private(
            "place_order",
            &[
                ("product_symbol", SWAP),
                ("side", "SELL"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "test_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/api/v3/order/test",
        ),
        private(
            "test_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/fapi/v1/order/test",
        ),
        private(
            "place_market_order",
            &[("product_symbol", SWAP), ("side", "BUY"), ("quantity", "1")],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_market_buy_order",
            &[("product_symbol", SPOT), ("quantity", "1")],
            "POST",
            "/api/v3/order",
        ),
        private(
            "place_market_sell_order",
            &[("product_symbol", SWAP), ("quantity", "1")],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_limit_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_limit_buy_order",
            &[
                ("product_symbol", SPOT),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/api/v3/order",
        ),
        private(
            "place_limit_sell_order",
            &[
                ("product_symbol", SWAP),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_post_only_limit_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/api/v3/order",
        ),
        private(
            "place_post_only_limit_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_post_only_limit_buy_order",
            &[
                ("product_symbol", SWAP),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/fapi/v1/order",
        ),
        private(
            "place_post_only_limit_sell_order",
            &[
                ("product_symbol", SPOT),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "POST",
            "/api/v3/order",
        ),
        private(
            "cancel_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "DELETE",
            "/api/v3/order",
        ),
        private(
            "cancel_order",
            &[("product_symbol", SWAP), ("orderId", "1")],
            "DELETE",
            "/fapi/v1/order",
        ),
        private(
            "get_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "GET",
            "/api/v3/order",
        ),
        private(
            "get_order",
            &[("product_symbol", SWAP), ("origClientOrderId", "abc")],
            "GET",
            "/fapi/v1/order",
        ),
        private(
            "get_open_orders",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/openOrders",
        ),
        private(
            "get_open_orders",
            &[("product_symbol", SWAP), ("orderId", "1")],
            "GET",
            "/fapi/v1/openOrder",
        ),
        private(
            "get_all_open_orders",
            &[("market_type", "spot")],
            "GET",
            "/api/v3/openOrders",
        ),
        private(
            "get_all_open_orders",
            &[("market_type", "swap")],
            "GET",
            "/fapi/v1/openOrders",
        ),
        private(
            "cancel_all_open_orders",
            &[("product_symbol", SPOT)],
            "DELETE",
            "/api/v3/openOrders",
        ),
        private(
            "cancel_all_open_orders",
            &[("product_symbol", SWAP)],
            "DELETE",
            "/fapi/v1/allOpenOrders",
        ),
        private(
            "get_future_all_order",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/allOrders",
        ),
        private(
            "get_all_orders",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/allOrders",
        ),
        private(
            "get_account_trades",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/myTrades",
        ),
        private(
            "get_account_trades",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/userTrades",
        ),
        private("get_future_position", &[], "GET", "/fapi/v3/positionRisk"),
        private(
            "create_oco_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("quantity", "1"),
                ("aboveType", "LIMIT_MAKER"),
                ("belowType", "STOP_LOSS"),
                ("abovePrice", "110"),
                ("belowStopPrice", "90"),
            ],
            "POST",
            "/api/v3/orderList/oco",
        ),
        private(
            "create_oto_order",
            &[
                ("product_symbol", SPOT),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("workingTimeInForce", "GTC"),
                ("pendingType", "MARKET"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
            ],
            "POST",
            "/api/v3/orderList/oto",
        ),
        private(
            "create_otoco_order",
            &[
                ("product_symbol", SPOT),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("workingTimeInForce", "GTC"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
                ("pendingAboveType", "LIMIT_MAKER"),
                ("pendingAbovePrice", "110"),
            ],
            "POST",
            "/api/v3/orderList/otoco",
        ),
        private(
            "get_prevented_matches",
            &[("product_symbol", SPOT), ("preventedMatchId", "1")],
            "GET",
            "/api/v3/myPreventedMatches",
        ),
        private(
            "get_allocations",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/myAllocations",
        ),
        private(
            "get_order_rate_limit",
            &[],
            "GET",
            "/api/v3/rateLimit/order",
        ),
        private(
            "place_futures_algo_order",
            &[
                ("product_symbol", SWAP),
                ("side", "SELL"),
                ("type", "STOP_MARKET"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
            ],
            "POST",
            "/fapi/v1/algoOrder",
        ),
        private(
            "cancel_futures_algo_order",
            &[("algoId", "1")],
            "DELETE",
            "/fapi/v1/algoOrder",
        ),
        private(
            "get_futures_algo_order",
            &[("clientAlgoId", "abc")],
            "GET",
            "/fapi/v1/algoOrder",
        ),
        private(
            "get_all_open_futures_algo_orders",
            &[],
            "GET",
            "/fapi/v1/openAlgoOrders",
        ),
        private(
            "get_all_futures_algo_orders",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/allAlgoOrders",
        ),
        private(
            "cancel_all_open_futures_algo_orders",
            &[("product_symbol", SWAP)],
            "DELETE",
            "/fapi/v1/algoOpenOrders",
        ),
        private(
            "place_coin_futures_algo_order",
            &[(
                "fields",
                r#"{"algoType":"CONDITIONAL","symbol":"BTCUSD_PERP","side":"SELL","type":"STOP_MARKET","quantity":"1","triggerPrice":"49000"}"#,
            )],
            "POST",
            "/dapi/v1/algoOrder",
        ),
        private(
            "cancel_coin_futures_algo_order",
            &[("fields", r#"{"algoId":"123"}"#)],
            "DELETE",
            "/dapi/v1/algoOrder",
        ),
        private(
            "get_coin_futures_algo_order",
            &[("fields", r#"{"clientAlgoId":"abc"}"#)],
            "GET",
            "/dapi/v1/algoOrder",
        ),
        private(
            "cancel_all_coin_futures_algo_open_orders",
            &[("fields", r#"{"symbol":"BTCUSD_PERP"}"#)],
            "DELETE",
            "/dapi/v1/algoOpenOrders",
        ),
        private(
            "get_coin_futures_open_algo_orders",
            &[],
            "GET",
            "/dapi/v1/openAlgoOrders",
        ),
        private(
            "get_all_coin_futures_algo_orders",
            &[("fields", r#"{"symbol":"BTCUSD_PERP","limit":"100"}"#)],
            "GET",
            "/dapi/v1/allAlgoOrders",
        ),
    ]);
}

#[test]
fn account_wallet_and_stream_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_spot_fee_rates",
            &[("product_symbol", SPOT)],
            "GET",
            "/api/v3/account/commission",
        ),
        private(
            "get_futures_fee_rates",
            &[("product_symbol", SWAP)],
            "GET",
            "/fapi/v1/commissionRate",
        ),
        private(
            "get_account_balance",
            &[("market_type", "spot")],
            "GET",
            "/api/v3/account",
        ),
        private(
            "get_account_balance",
            &[("market_type", "swap")],
            "GET",
            "/fapi/v3/balance",
        ),
        private("get_income_history", &[], "GET", "/fapi/v1/income"),
        private("get_futures_account_info", &[], "GET", "/fapi/v3/account"),
        private(
            "get_wallet_balance",
            &[],
            "GET",
            "/sapi/v1/asset/wallet/balance",
        ),
        private(
            "get_funding_wallet",
            &[],
            "POST",
            "/sapi/v1/asset/get-funding-asset",
        ),
        private(
            "create_universal_transfer",
            &[
                ("type", "MAIN_UMFUTURE"),
                ("asset", "USDT"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/asset/transfer",
        ),
        private(
            "get_universal_transfer_history",
            &[("type", "MAIN_UMFUTURE")],
            "GET",
            "/sapi/v1/asset/transfer",
        ),
        private(
            "create_futures_listen_key",
            &[],
            "POST",
            "/fapi/v1/listenKey",
        ),
        private(
            "keep_alive_futures_listen_key",
            &[],
            "PUT",
            "/fapi/v1/listenKey",
        ),
        private(
            "close_futures_listen_key",
            &[],
            "DELETE",
            "/fapi/v1/listenKey",
        ),
    ]);
}

#[test]
fn coin_futures_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_coin_futures_exchange_info",
            &[],
            "GET",
            "/dapi/v1/exchangeInfo",
        ),
        public(
            "get_coin_futures_orderbook",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/depth",
        ),
        public(
            "get_coin_futures_trades",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/trades",
        ),
        public(
            "get_coin_futures_klines",
            &[("symbol", "BTCUSD_PERP"), ("interval", "1m")],
            "GET",
            "/dapi/v1/klines",
        ),
        public(
            "get_coin_futures_ticker",
            &[("pair", "BTCUSD")],
            "GET",
            "/dapi/v1/ticker/price",
        ),
        public(
            "get_coin_futures_mark_price",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/premiumIndex",
        ),
        public(
            "get_coin_futures_funding_rate",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/fundingRate",
        ),
        private("get_coin_futures_balance", &[], "GET", "/dapi/v1/balance"),
        private("get_coin_futures_account", &[], "GET", "/dapi/v1/account"),
        private(
            "get_coin_futures_positions",
            &[("pair", "BTCUSD")],
            "GET",
            "/dapi/v1/positionRisk",
        ),
        private(
            "get_coin_futures_open_orders",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/openOrders",
        ),
        private(
            "get_coin_futures_order",
            &[("symbol", "BTCUSD_PERP"), ("orderId", "1")],
            "GET",
            "/dapi/v1/order",
        ),
        private(
            "place_coin_futures_order",
            &[
                ("symbol", "BTCUSD_PERP"),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("price", "100"),
                ("timeInForce", "GTC"),
            ],
            "POST",
            "/dapi/v1/order",
        ),
        private(
            "cancel_coin_futures_order",
            &[("symbol", "BTCUSD_PERP"), ("origClientOrderId", "abc")],
            "DELETE",
            "/dapi/v1/order",
        ),
        private(
            "cancel_all_coin_futures_orders",
            &[("symbol", "BTCUSD_PERP")],
            "DELETE",
            "/dapi/v1/allOpenOrders",
        ),
    ]);
}

#[test]
fn convert_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_convert_pairs",
            &[("fromAsset", "BTC")],
            "GET",
            "/sapi/v1/convert/exchangeInfo",
        ),
        private(
            "get_convert_asset_info",
            &[],
            "GET",
            "/sapi/v1/convert/assetInfo",
        ),
        private(
            "get_convert_quote",
            &[
                ("fromAsset", "BTC"),
                ("toAsset", "USDT"),
                ("fromAmount", "1"),
            ],
            "POST",
            "/sapi/v1/convert/getQuote",
        ),
        private(
            "accept_convert_quote",
            &[("quoteId", "q1")],
            "POST",
            "/sapi/v1/convert/acceptQuote",
        ),
        private(
            "get_convert_order_status",
            &[("orderId", "1")],
            "GET",
            "/sapi/v1/convert/orderStatus",
        ),
        private(
            "get_convert_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700086400000")],
            "GET",
            "/sapi/v1/convert/tradeFlow",
        ),
        private(
            "place_convert_limit_order",
            &[
                ("baseAsset", "BTC"),
                ("quoteAsset", "USDT"),
                ("limitPrice", "100"),
                ("side", "BUY"),
                ("expiredType", "1_D"),
                ("baseAmount", "1"),
            ],
            "POST",
            "/sapi/v1/convert/limit/placeOrder",
        ),
        private(
            "cancel_convert_limit_order",
            &[("orderId", "1")],
            "POST",
            "/sapi/v1/convert/limit/cancelOrder",
        ),
        private(
            "get_open_convert_limit_orders",
            &[],
            "GET",
            "/sapi/v1/convert/limit/queryOpenOrders",
        ),
    ]);
}

#[test]
fn margin_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_all_margin_assets",
            &[],
            "GET",
            "/sapi/v1/margin/allAssets",
        ),
        private(
            "get_all_cross_margin_pairs",
            &[],
            "GET",
            "/sapi/v1/margin/allPairs",
        ),
        private(
            "get_all_isolated_margin_symbols",
            &[],
            "GET",
            "/sapi/v1/margin/isolated/allPairs",
        ),
        private(
            "get_margin_price_index",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/sapi/v1/margin/priceIndex",
        ),
        private(
            "get_cross_margin_account",
            &[],
            "GET",
            "/sapi/v1/margin/account",
        ),
        private(
            "get_isolated_margin_account",
            &[],
            "GET",
            "/sapi/v1/margin/isolated/account",
        ),
        private(
            "margin_borrow_repay",
            &[("asset", "USDT"), ("amount", "1"), ("type", "BORROW")],
            "POST",
            "/sapi/v1/margin/borrow-repay",
        ),
        private(
            "get_margin_borrow_repay_records",
            &[("type", "REPAY")],
            "GET",
            "/sapi/v1/margin/borrow-repay",
        ),
        private(
            "get_margin_interest_history",
            &[],
            "GET",
            "/sapi/v1/margin/interestHistory",
        ),
        private(
            "get_margin_max_borrowable",
            &[("asset", "USDT")],
            "GET",
            "/sapi/v1/margin/maxBorrowable",
        ),
        private(
            "get_margin_max_transferable",
            &[("asset", "USDT")],
            "GET",
            "/sapi/v1/margin/maxTransferable",
        ),
        private(
            "place_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/sapi/v1/margin/order",
        ),
        private(
            "cancel_margin_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "DELETE",
            "/sapi/v1/margin/order",
        ),
        private(
            "get_margin_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "GET",
            "/sapi/v1/margin/order",
        ),
        private(
            "get_open_margin_orders",
            &[],
            "GET",
            "/sapi/v1/margin/openOrders",
        ),
        private(
            "cancel_all_open_margin_orders",
            &[("product_symbol", SPOT)],
            "DELETE",
            "/sapi/v1/margin/openOrders",
        ),
        private(
            "get_all_margin_orders",
            &[("product_symbol", SPOT)],
            "GET",
            "/sapi/v1/margin/allOrders",
        ),
        private(
            "get_margin_account_trades",
            &[("product_symbol", SPOT)],
            "GET",
            "/sapi/v1/margin/myTrades",
        ),
    ]);
}

#[test]
fn options_routes_match_official_paths() {
    const OPT: &str = "BTC-260925-100000-C";
    assert_cases(&[
        public(
            "get_options_exchange_info",
            &[],
            "GET",
            "/eapi/v1/exchangeInfo",
        ),
        public(
            "get_options_exercise_history",
            &[],
            "GET",
            "/eapi/v1/exerciseHistory",
        ),
        public(
            "get_options_index_price",
            &[("underlying", "BTCUSDT")],
            "GET",
            "/eapi/v1/index",
        ),
        public(
            "get_options_klines",
            &[("product_symbol", OPT), ("interval", "1m")],
            "GET",
            "/eapi/v1/klines",
        ),
        public(
            "get_options_open_interest",
            &[("underlyingAsset", "BTC"), ("expiration", "260925")],
            "GET",
            "/eapi/v1/openInterest",
        ),
        public(
            "get_options_mark_price",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/mark",
        ),
        public(
            "get_options_orderbook",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/depth",
        ),
        public(
            "get_options_block_trades",
            &[],
            "GET",
            "/eapi/v1/blockTrades",
        ),
        public(
            "get_options_trades",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/trades",
        ),
        public("ping_options", &[], "GET", "/eapi/v1/ping"),
        public(
            "get_options_ticker",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/ticker",
        ),
        private(
            "get_options_account_bill",
            &[("currency", "USDT")],
            "GET",
            "/eapi/v1/bill",
        ),
        private(
            "get_options_margin_account",
            &[],
            "GET",
            "/eapi/v1/marginAccount",
        ),
        private(
            "get_options_account_trades",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/userTrades",
        ),
        private(
            "cancel_all_options_orders_by_underlying",
            &[("underlying", "BTCUSDT")],
            "DELETE",
            "/eapi/v1/allOpenOrdersByUnderlying",
        ),
        private(
            "cancel_all_options_orders",
            &[("product_symbol", OPT)],
            "DELETE",
            "/eapi/v1/allOpenOrders",
        ),
        private(
            "place_options_batch_orders",
            &[(
                "orders",
                r#"[{"symbol":"BTC-260925-100000-C","side":"BUY","type":"LIMIT","quantity":"1","price":"5"}]"#,
            )],
            "POST",
            "/eapi/v1/batchOrders",
        ),
        private(
            "cancel_options_batch_orders",
            &[("product_symbol", OPT), ("orderIds", "[1,2]")],
            "DELETE",
            "/eapi/v1/batchOrders",
        ),
        private(
            "get_options_order",
            &[("product_symbol", OPT), ("orderId", "1")],
            "GET",
            "/eapi/v1/order",
        ),
        private(
            "place_options_order",
            &[
                ("product_symbol", OPT),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("price", "5"),
                ("timeInForce", "GTC"),
            ],
            "POST",
            "/eapi/v1/order",
        ),
        private(
            "cancel_options_order",
            &[("product_symbol", OPT), ("orderId", "1")],
            "DELETE",
            "/eapi/v1/order",
        ),
        private("get_options_positions", &[], "GET", "/eapi/v1/position"),
        private("get_open_options_orders", &[], "GET", "/eapi/v1/openOrders"),
        private(
            "get_options_order_history",
            &[("product_symbol", OPT)],
            "GET",
            "/eapi/v1/historyOrders",
        ),
        private("get_options_commission", &[], "GET", "/eapi/v1/commission"),
        private(
            "get_options_exercise_records",
            &[],
            "GET",
            "/eapi/v1/exerciseRecord",
        ),
        private(
            "create_options_listen_key",
            &[],
            "POST",
            "/eapi/v1/listenKey",
        ),
        private(
            "keep_alive_options_listen_key",
            &[],
            "PUT",
            "/eapi/v1/listenKey",
        ),
        private(
            "close_options_listen_key",
            &[],
            "DELETE",
            "/eapi/v1/listenKey",
        ),
    ]);
}

#[test]
fn equity_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_equity_quote",
            &[("product_symbol", "AAPL-USDC-EQUITY")],
            "GET",
            "/sapi/v1/equity/market/quote",
        ),
        private(
            "place_equity_order",
            &[
                ("product_symbol", "AAPL-USDC-EQUITY"),
                ("side", "BUY"),
                ("orderType", "MARKET"),
                ("notional", "10"),
            ],
            "POST",
            "/sapi/v1/equity/order/place",
        ),
        public(
            "get_equity_exchange_info",
            &[],
            "GET",
            "/sapi/v1/equity/market/exchangeInfo",
        ),
        public(
            "get_equity_tokenized_assets",
            &[],
            "GET",
            "/sapi/v1/equity/market/tokenized-assets",
        ),
        private(
            "cancel_equity_order",
            &[("orderId", "1")],
            "POST",
            "/sapi/v1/equity/order/cancel",
        ),
        private(
            "cancel_all_equity_orders",
            &[],
            "POST",
            "/sapi/v1/equity/order/cancel-all",
        ),
        private(
            "get_open_equity_orders",
            &[],
            "GET",
            "/sapi/v1/equity/order/open-orders",
        ),
        private(
            "get_equity_order_history",
            &[("startTime", "1700000000000"), ("endTime", "1700086400000")],
            "GET",
            "/sapi/v1/equity/order/history",
        ),
        private(
            "get_equity_order_detail",
            &[("orderId", "1")],
            "GET",
            "/sapi/v1/equity/order/detail",
        ),
        private(
            "get_equity_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700086400000")],
            "GET",
            "/sapi/v1/equity/trade/history",
        ),
        private(
            "mint_equity_token",
            &[("underlyingAsset", "AAPL"), ("underlyingAssetAmount", "1")],
            "POST",
            "/sapi/v1/equity/tokenized/mint",
        ),
        private(
            "redeem_equity_token",
            &[("tokenizedAsset", "AAPLON"), ("tokenizedAssetAmount", "1")],
            "POST",
            "/sapi/v1/equity/tokenized/redeem",
        ),
        private(
            "get_equity_convert_status",
            &[("issuerRequestId", "r1"), ("convertType", "MINT")],
            "GET",
            "/sapi/v1/equity/tokenized/convert-status",
        ),
        private(
            "get_equity_convert_history",
            &[],
            "GET",
            "/sapi/v1/equity/tokenized/history",
        ),
        private(
            "get_equity_corp_action_history",
            &[
                ("limit", "20"),
                ("lastTime", "1700000000000"),
                ("lastId", "7"),
            ],
            "GET",
            "/sapi/v1/equity/corp-action/history",
        ),
        private(
            "get_bstocks_corp_action_history",
            &[("limit", "100")],
            "GET",
            "/sapi/v1/bstocks/corp-action/history",
        ),
        private(
            "mint_equity_token",
            &[
                ("underlyingAsset", "AAPL"),
                ("underlyingAssetAmount", "1"),
                ("tokenizedAssetSettleWalletType", "MAIN"),
            ],
            "POST",
            "/sapi/v1/equity/tokenized/mint",
        ),
        private(
            "sign_equity_disclaimer",
            &[],
            "POST",
            "/sapi/v1/equity/account/disclaimer",
        ),
        private(
            "create_or_renew_equity_listen_key",
            &[],
            "POST",
            "/sapi/v1/equity/listenKey",
        ),
    ]);
}

type OfflineCase<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Every case must fail input validation before any request, the time sync included, is sent.
/// Names are private dispatch names; a `public ` prefix sends the case through `public_request`.
fn assert_rejected_offline(cases: &[OfflineCase<'static>]) {
    let local = "http://127.0.0.1:9";
    let client = BinanceClient::with_all_base_urls(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        Duration::from_secs(10),
        local.to_string(),
        local.to_string(),
        local.to_string(),
    )
    .expect("client")
    .with_portfolio_margin_base_url(local)
    .with_coin_futures_base_url(local)
    .with_alpha_base_url(local);
    for &(name, params) in cases {
        let client = client.clone();
        let params: Vec<(String, String)> = params
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect();
        let error = block_on(async move {
            match name.strip_prefix("public ") {
                Some(public) => client.public_request(public, params).await,
                None => client.private_request(name, params).await,
            }
        })
        .expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
}

#[test]
fn retired_dual_investment_and_repay_fields_are_rejected() {
    // Advanced Earn change log 2026-08-31 retired the auto-compound route and the subscribe
    // field; the PM Pro docs list neither repay with a `from` field any more.
    assert_rejected_offline(&[
        (
            "subscribe_dual_investment_products",
            &[
                ("id", "1"),
                ("orderId", "2"),
                ("depositAmount", "1.25"),
                ("autoCompoundPlan", "NONE"),
            ],
        ),
        (
            "pm_pro_portfolio_margin_pro_bankruptcy_loan_repay",
            &[("from", "SPOT")],
        ),
        (
            "repay_pm_pro_futures_negative_balance",
            &[("from", "MARGIN")],
        ),
        (
            "algo_volume_participation_spot_algo",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("quantity", "1.25"),
                ("urgency", "LOW"),
                ("vpTimeLimit", "200"),
            ],
        ),
    ]);
    let client = BinanceClient::with_all_base_urls(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        Duration::from_secs(10),
        "http://127.0.0.1:9".to_string(),
        "http://127.0.0.1:9".to_string(),
        "http://127.0.0.1:9".to_string(),
    )
    .expect("client");
    let error = block_on(async move {
        client
            .private_request(
                "change_auto_compound_status",
                vec![("positionId".to_string(), "1".to_string())],
            )
            .await
    })
    .expect_err("retired route");
    assert!(
        error.to_string().contains("change_auto_compound_status"),
        "{error}"
    );
}

#[test]
fn documented_client_ids_and_optional_email_reach_the_wire() {
    // The docs name a list or order by either ID, and make the sub-account email optional.
    let get = capture(&private(
        "get_pm_margin_oco",
        &[("origClientOrderId", "my-list")],
        "GET",
        "/papi/v1/margin/orderList",
    ));
    assert!(get.contains("origClientOrderId=my-list"), "{get}");
    let cancel = capture(&private(
        "cancel_pm_margin_oco",
        &[
            ("product_symbol", SPOT),
            ("listClientOrderId", "my-list"),
            ("newClientOrderId", "my-cancel"),
        ],
        "DELETE",
        "/papi/v1/margin/orderList",
    ));
    assert!(cancel.contains("listClientOrderId=my-list"), "{cancel}");
    assert!(cancel.contains("newClientOrderId=my-cancel"), "{cancel}");
    let detail = capture(&private(
        "get_equity_order_detail",
        &[("clientOrderId", "my-order")],
        "GET",
        "/sapi/v1/equity/order/detail",
    ));
    assert!(detail.contains("clientOrderId=my-order"), "{detail}");
    let statistics = capture(&private(
        "get_subaccount_transaction_statistics",
        &[],
        "GET",
        "/sapi/v1/sub-account/transaction-statistics",
    ));
    assert!(!statistics.contains("email="), "{statistics}");
    assert_rejected_offline(&[
        ("get_pm_margin_oco", &[]),
        ("cancel_pm_margin_oco", &[("product_symbol", SPOT)]),
        ("get_equity_order_detail", &[]),
    ]);
}

#[test]
fn stock_settle_wallets_and_corporate_action_pages_are_checked() {
    assert_rejected_offline(&[
        (
            "mint_equity_token",
            &[
                ("underlyingAsset", "AAPL"),
                ("underlyingAssetAmount", "1"),
                ("tokenizedAssetSettleWalletType", "SPOT"),
            ],
        ),
        ("get_equity_corp_action_history", &[]),
        ("get_equity_corp_action_history", &[("limit", "101")]),
        (
            "get_bstocks_corp_action_history",
            &[("limit", "5"), ("lastId", "0")],
        ),
    ]);
}

#[test]
fn spot_quote_notional_limits_reach_the_wire_and_are_checked() {
    // Reaching the route means the official field table accepted the cap.
    let request = capture(&private(
        "place_order",
        &[
            ("product_symbol", SPOT),
            ("side", "BUY"),
            ("type", "LIMIT"),
            ("timeInForce", "GTC"),
            ("price", "30"),
            ("quantity", "10"),
            ("quoteNotionalLimit", "250"),
        ],
        "POST",
        "/api/v3/order",
    ));
    assert!(request.contains("quoteNotionalLimit=250"), "{request}");
    assert_rejected_offline(&[
        (
            "place_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("type", "MARKET"),
                ("quantity", "1"),
                ("quoteNotionalLimit", "5"),
            ],
        ),
        (
            "place_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quoteOrderQty", "10"),
                ("quoteNotionalLimit", "5"),
            ],
        ),
        (
            "cancel_replace_spot_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("type", "MARKET"),
                ("cancelReplaceMode", "STOP_ON_FAILURE"),
                ("cancelOrderId", "1"),
                ("quantity", "1"),
                ("quoteNotionalLimit", "5"),
            ],
        ),
        (
            "create_oto_order",
            &[
                ("product_symbol", SPOT),
                ("workingType", "LIMIT"),
                ("workingSide", "SELL"),
                ("workingPrice", "30"),
                ("workingQuantity", "1"),
                ("workingTimeInForce", "GTC"),
                ("workingQuoteNotionalLimit", "31"),
                ("pendingType", "MARKET"),
                ("pendingSide", "BUY"),
                ("pendingQuantity", "1"),
            ],
        ),
    ]);
}

#[test]
fn documented_order_options_reach_the_wire() {
    const CM: &str = "BTCUSD_PERP";
    // Each case is (method, params, path, fields the request must carry).
    type Case = (
        &'static str,
        &'static [(&'static str, &'static str)],
        &'static str,
        &'static [&'static str],
    );
    let cases: &[Case] = &[
        (
            "place_pm_um_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("timeInForce", "GTC"),
                ("quantity", "1"),
                ("priceMatch", "QUEUE"),
            ],
            "/papi/v1/um/order",
            &["priceMatch=QUEUE", "type=LIMIT"],
        ),
        (
            "place_pm_um_algo_order",
            &[
                ("product_symbol", SWAP),
                ("side", "SELL"),
                ("type", "STOP"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
                ("priceMatch", "OPPONENT_5"),
            ],
            "/papi/v1/um/algo/order",
            &["priceMatch=OPPONENT_5", "algoType=CONDITIONAL"],
        ),
        (
            "place_pm_cm_algo_order",
            &[
                ("product_symbol", CM),
                ("side", "SELL"),
                ("type", "TRAILING_STOP_MARKET"),
                ("quantity", "1"),
                ("callbackRate", "20"),
            ],
            "/papi/v1/cm/algo/order",
            &[
                "symbol=BTCUSD_PERP",
                "callbackRate=20",
                "algoType=CONDITIONAL",
            ],
        ),
        (
            "place_pm_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quoteOrderQty", "50"),
            ],
            "/papi/v1/margin/order",
            &["quoteOrderQty=50"],
        ),
        (
            "place_pm_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("type", "STOP_LOSS_LIMIT"),
                ("quantity", "1"),
                ("price", "89"),
                ("stopPrice", "90"),
                ("timeInForce", "GTC"),
            ],
            "/papi/v1/margin/order",
            &["stopPrice=90", "type=STOP_LOSS_LIMIT"],
        ),
        (
            "place_coin_futures_order",
            &[
                ("symbol", CM),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("timeInForce", "GTC"),
                ("priceMatch", "QUEUE_5"),
                ("selfTradePreventionMode", "EXPIRE_MAKER"),
            ],
            "/dapi/v1/order",
            &["priceMatch=QUEUE_5", "selfTradePreventionMode=EXPIRE_MAKER"],
        ),
        (
            "get_wallet_balance",
            &[("needBalanceDetail", "true")],
            "/sapi/v1/asset/wallet/balance",
            &["needBalanceDetail=true"],
        ),
        (
            "get_all_isolated_margin_symbols",
            &[("product_symbol", SPOT)],
            "/sapi/v1/margin/isolated/allPairs",
            &["symbol=BTCUSDT"],
        ),
    ];
    for &(method, params, path, fields) in cases {
        let verb = if method.starts_with("get_") {
            "GET"
        } else {
            "POST"
        };
        let request = capture(&private(method, params, verb, path));
        for field in fields {
            assert!(request.contains(field), "{method} {field}: {request}");
        }
    }
    let request = capture(&public(
        "get_options_block_trades",
        &[("product_symbol", "BTC-261225-90000-C"), ("limit", "10")],
        "GET",
        "/eapi/v1/blockTrades",
    ));
    assert!(request.contains("symbol=BTC-261225-90000-C"), "{request}");
    assert!(request.contains("limit=10"), "{request}");
}

#[test]
fn conflicting_order_options_are_rejected_offline() {
    const CM: &str = "BTCUSD_PERP";
    assert_rejected_offline(&[
        // price and priceMatch are alternatives, and one of them is required.
        (
            "place_pm_um_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("timeInForce", "GTC"),
                ("quantity", "1"),
                ("price", "90"),
                ("priceMatch", "QUEUE"),
            ],
        ),
        (
            "place_pm_cm_algo_order",
            &[
                ("product_symbol", CM),
                ("side", "SELL"),
                ("type", "STOP"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
            ],
        ),
        (
            "place_coin_futures_order",
            &[
                ("symbol", CM),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("timeInForce", "GTC"),
            ],
        ),
        // COIN-M algo orders have no goodTillDate.
        (
            "place_pm_cm_algo_order",
            &[
                ("product_symbol", CM),
                ("side", "SELL"),
                ("type", "STOP_MARKET"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
                ("goodTillDate", "1893456000000"),
            ],
        ),
        ("cancel_pm_cm_algo_order", &[]),
        ("cancel_all_pm_cm_algo_orders", &[]),
        ("get_pm_cm_algo_order_history", &[]),
        (
            "place_pm_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
                ("quoteOrderQty", "50"),
            ],
        ),
        (
            "place_pm_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("type", "STOP_LOSS"),
                ("quantity", "1"),
            ],
        ),
        ("cancel_withdrawal", &[]),
        (
            "public get_coin_futures_basis",
            &[("pair", "BTCUSD"), ("period", "5m")],
        ),
        (
            "public get_coin_futures_open_interest_history",
            &[
                ("pair", "BTCUSD"),
                ("period", "5m"),
                ("contractType", "ALL"),
            ],
        ),
        // Convert dropped the one-minute quote.
        (
            "get_convert_quote",
            &[
                ("fromAsset", "BTC"),
                ("toAsset", "USDT"),
                ("fromAmount", "1"),
                ("validTime", "1m"),
            ],
        ),
    ]);
}

#[test]
fn shared_time_paging_and_recv_window_rules_cover_every_route() {
    // Hand-written REST methods, the catalog (inventory) transport and the timed API-key
    // listen key all reject what the schema routes reject, before any network call.
    assert_rejected_offline(&[
        ("get_flexible_earn_positions", &[("size", "0")]),
        ("get_subaccounts", &[("page", "0")]),
        ("get_cross_margin_account", &[("recvWindow", "70000")]),
        (
            "get_income_history",
            &[("startTime", "2000000000000"), ("endTime", "1000000000000")],
        ),
        ("public get_futures_funding_rate", &[("limit", "0")]),
        ("get_vip_loan_repayment_history", &[("limit", "0")]),
        ("get_pay_trade_history", &[("recvWindow", "70000")]),
        ("get_c2c_trade_history", &[("page", "0")]),
        (
            "public prediction_list_prediction_markets",
            &[("limit", "0")],
        ),
        (
            "create_or_renew_equity_listen_key",
            &[("recvWindow", "70000")],
        ),
    ]);
}

#[test]
fn spot_order_lists_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "create_oco_order",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("quantity", "1"),
                ("listClientOrderId", "same"),
                ("aboveClientOrderId", "same"),
                ("aboveType", "LIMIT_MAKER"),
                ("abovePrice", "110"),
                ("belowType", "STOP_LOSS"),
                ("belowStopPrice", "90"),
            ],
        ),
        (
            "create_oto_order",
            &[
                ("product_symbol", SPOT),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("pendingType", "MARKET"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
            ],
        ),
        (
            "create_otoco_order",
            &[
                ("product_symbol", SPOT),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("workingTimeInForce", "GTC"),
                ("workingStrategyType", "5"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
                ("pendingAboveType", "LIMIT_MAKER"),
                ("pendingAbovePrice", "110"),
            ],
        ),
    ]);
}

#[test]
fn simple_earn_and_loan_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_simple_earn_account",
            &[],
            "GET",
            "/sapi/v1/simple-earn/account",
        ),
        private(
            "get_flexible_earn_products",
            &[],
            "GET",
            "/sapi/v1/simple-earn/flexible/list",
        ),
        private(
            "get_locked_earn_products",
            &[],
            "GET",
            "/sapi/v1/simple-earn/locked/list",
        ),
        private(
            "get_flexible_earn_positions",
            &[],
            "GET",
            "/sapi/v1/simple-earn/flexible/position",
        ),
        private(
            "get_locked_earn_positions",
            &[],
            "GET",
            "/sapi/v1/simple-earn/locked/position",
        ),
        private(
            "subscribe_flexible_earn",
            &[("productId", "USDT001"), ("amount", "1")],
            "POST",
            "/sapi/v1/simple-earn/flexible/subscribe",
        ),
        private(
            "subscribe_locked_earn",
            &[("projectId", "USDT*30"), ("amount", "1")],
            "POST",
            "/sapi/v1/simple-earn/locked/subscribe",
        ),
        private(
            "redeem_flexible_earn",
            &[("productId", "USDT001"), ("redeemAll", "true")],
            "POST",
            "/sapi/v1/simple-earn/flexible/redeem",
        ),
        private(
            "redeem_locked_earn",
            &[("positionId", "1")],
            "POST",
            "/sapi/v1/simple-earn/locked/redeem",
        ),
        private(
            "get_flexible_earn_subscription_history",
            &[],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/subscriptionRecord",
        ),
        private(
            "get_locked_earn_subscription_history",
            &[],
            "GET",
            "/sapi/v1/simple-earn/locked/history/subscriptionRecord",
        ),
        private(
            "get_flexible_earn_redemption_history",
            &[],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/redemptionRecord",
        ),
        private(
            "get_locked_earn_redemption_history",
            &[],
            "GET",
            "/sapi/v1/simple-earn/locked/history/redemptionRecord",
        ),
        private(
            "get_flexible_earn_rewards_history",
            &[("type", "BONUS")],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/rewardsRecord",
        ),
        // The docs list ALL as the default reward type.
        private(
            "get_flexible_earn_rewards_history",
            &[("type", "ALL")],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/rewardsRecord",
        ),
        private(
            "get_locked_earn_rewards_history",
            &[],
            "GET",
            "/sapi/v1/simple-earn/locked/history/rewardsRecord",
        ),
        private(
            "check_flexible_loan_collateral_repay_rate",
            &[("loanCoin", "USDT"), ("collateralCoin", "BTC")],
            "GET",
            "/sapi/v2/loan/flexible/repay/rate",
        ),
        private(
            "adjust_flexible_loan_ltv",
            &[
                ("loanCoin", "USDT"),
                ("collateralCoin", "BTC"),
                ("adjustmentAmount", "1"),
                ("direction", "ADDITIONAL"),
            ],
            "POST",
            "/sapi/v2/loan/flexible/adjust/ltv",
        ),
        private(
            "borrow_flexible_loan",
            &[
                ("loanCoin", "USDT"),
                ("collateralCoin", "BTC"),
                ("loanAmount", "1"),
            ],
            "POST",
            "/sapi/v2/loan/flexible/borrow",
        ),
        private(
            "repay_flexible_loan",
            &[
                ("loanCoin", "USDT"),
                ("collateralCoin", "BTC"),
                ("repayAmount", "1"),
            ],
            "POST",
            "/sapi/v2/loan/flexible/repay",
        ),
        private(
            "get_flexible_loan_assets",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/loanable/data",
        ),
        private(
            "get_flexible_loan_borrow_history",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/borrow/history",
        ),
        private(
            "get_flexible_loan_collateral_assets",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/collateral/data",
        ),
        private(
            "get_flexible_loan_interest_rate_history",
            &[("coin", "USDT")],
            "GET",
            "/sapi/v2/loan/interestRateHistory",
        ),
        private(
            "get_flexible_loan_liquidation_history",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/liquidation/history",
        ),
        private(
            "get_flexible_loan_ltv_adjustment_history",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/ltv/adjustment/history",
        ),
        private(
            "get_flexible_loan_ongoing_orders",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/ongoing/orders",
        ),
        private(
            "get_flexible_loan_repayment_history",
            &[],
            "GET",
            "/sapi/v2/loan/flexible/repay/history",
        ),
    ]);
}

#[test]
fn staking_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_eth_staking_account",
            &[],
            "GET",
            "/sapi/v2/eth-staking/account",
        ),
        private(
            "get_eth_staking_quota",
            &[],
            "GET",
            "/sapi/v1/eth-staking/eth/quota",
        ),
        private(
            "get_eth_redemption_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/eth/history/redemptionHistory",
        ),
        private(
            "get_eth_staking_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/eth/history/stakingHistory",
        ),
        private(
            "get_wbeth_rate_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/eth/history/rateHistory",
        ),
        private(
            "get_wbeth_rewards_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/eth/history/wbethRewardsHistory",
        ),
        private(
            "get_wbeth_unwrap_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/wbeth/history/unwrapHistory",
        ),
        private(
            "get_wbeth_wrap_history",
            &[],
            "GET",
            "/sapi/v1/eth-staking/wbeth/history/wrapHistory",
        ),
        private(
            "redeem_eth_staking",
            &[("amount", "1")],
            "POST",
            "/sapi/v1/eth-staking/eth/redeem",
        ),
        private(
            "subscribe_eth_staking",
            &[("amount", "1")],
            "POST",
            "/sapi/v2/eth-staking/eth/stake",
        ),
        private(
            "wrap_beth",
            &[("amount", "1")],
            "POST",
            "/sapi/v1/eth-staking/wbeth/wrap",
        ),
        private(
            "get_onchain_yields_personal_quota",
            &[("projectId", "p1")],
            "GET",
            "/sapi/v1/onchain-yields/locked/personalLeftQuota",
        ),
        private(
            "get_onchain_yields_products",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/locked/list",
        ),
        private(
            "get_onchain_yields_positions",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/locked/position",
        ),
        private(
            "get_onchain_yields_redemption_history",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/locked/history/redemptionRecord",
        ),
        private(
            "get_onchain_yields_rewards_history",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/locked/history/rewardsRecord",
        ),
        private(
            "preview_onchain_yields_subscription",
            &[("projectId", "p1"), ("amount", "1")],
            "GET",
            "/sapi/v1/onchain-yields/locked/subscriptionPreview",
        ),
        private(
            "get_onchain_yields_subscription_history",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/locked/history/subscriptionRecord",
        ),
        private(
            "get_onchain_yields_account",
            &[],
            "GET",
            "/sapi/v1/onchain-yields/account",
        ),
        private(
            "redeem_onchain_yields",
            &[("positionId", "1")],
            "POST",
            "/sapi/v1/onchain-yields/locked/redeem",
        ),
        private(
            "set_onchain_yields_auto_subscribe",
            &[("positionId", "1"), ("autoSubscribe", "true")],
            "POST",
            "/sapi/v1/onchain-yields/locked/setAutoSubscribe",
        ),
        private(
            "set_onchain_yields_redeem_option",
            &[("positionId", "1"), ("redeemTo", "SPOT")],
            "POST",
            "/sapi/v1/onchain-yields/locked/setRedeemOption",
        ),
        private(
            "subscribe_onchain_yields",
            &[("projectId", "p1"), ("amount", "1")],
            "POST",
            "/sapi/v1/onchain-yields/locked/subscribe",
        ),
        private(
            "get_soft_staking_products",
            &[],
            "GET",
            "/sapi/v1/soft-staking/list",
        ),
        private(
            "get_soft_staking_rewards_history",
            &[],
            "GET",
            "/sapi/v1/soft-staking/history/rewardsRecord",
        ),
        private(
            "set_soft_staking",
            &[("softStaking", "true")],
            "GET",
            "/sapi/v1/soft-staking/set",
        ),
        private(
            "claim_sol_boost_rewards",
            &[],
            "POST",
            "/sapi/v1/sol-staking/sol/claim",
        ),
        private(
            "get_bnsol_rate_history",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/history/rateHistory",
        ),
        private(
            "get_bnsol_rewards_history",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/history/bnsolRewardsHistory",
        ),
        private(
            "get_sol_boost_rewards_history",
            &[("type", "CLAIM")],
            "GET",
            "/sapi/v1/sol-staking/sol/history/boostRewardsHistory",
        ),
        private(
            "get_sol_redemption_history",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/history/redemptionHistory",
        ),
        private(
            "get_sol_staking_history",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/history/stakingHistory",
        ),
        private(
            "get_sol_staking_quota",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/quota",
        ),
        private(
            "get_sol_unclaimed_rewards",
            &[],
            "GET",
            "/sapi/v1/sol-staking/sol/history/unclaimedRewards",
        ),
        private(
            "redeem_sol_staking",
            &[("amount", "1")],
            "POST",
            "/sapi/v1/sol-staking/sol/redeem",
        ),
        private(
            "get_sol_staking_account",
            &[],
            "GET",
            "/sapi/v1/sol-staking/account",
        ),
        private(
            "subscribe_sol_staking",
            &[("amount", "1")],
            "POST",
            "/sapi/v1/sol-staking/sol/stake",
        ),
    ]);
}

#[test]
fn subaccount_routes_match_official_paths() {
    const EMAIL: &str = "sub@example.com";
    assert_cases(&[
        private("get_subaccounts", &[], "GET", "/sapi/v1/sub-account/list"),
        private(
            "get_subaccount_status",
            &[],
            "GET",
            "/sapi/v1/sub-account/status",
        ),
        private(
            "get_subaccount_transaction_statistics",
            &[("email", EMAIL)],
            "GET",
            "/sapi/v1/sub-account/transaction-statistics",
        ),
        private(
            "get_subaccount_futures_position_risk",
            &[("email", EMAIL), ("futuresType", "1")],
            "GET",
            "/sapi/v2/sub-account/futures/positionRisk",
        ),
        private(
            "get_subaccount_futures_account",
            &[("email", EMAIL), ("futuresType", "1")],
            "GET",
            "/sapi/v2/sub-account/futures/account",
        ),
        private(
            "get_subaccount_margin_account",
            &[("email", EMAIL)],
            "GET",
            "/sapi/v1/sub-account/margin/account",
        ),
        private(
            "get_subaccount_futures_summary",
            &[("futuresType", "1")],
            "GET",
            "/sapi/v2/sub-account/futures/accountSummary",
        ),
        private(
            "get_subaccount_margin_summary",
            &[],
            "GET",
            "/sapi/v1/sub-account/margin/accountSummary",
        ),
        private(
            "get_subaccount_assets",
            &[("email", EMAIL)],
            "GET",
            "/sapi/v4/sub-account/assets",
        ),
        private(
            "get_subaccount_spot_summary",
            &[],
            "GET",
            "/sapi/v1/sub-account/spotSummary",
        ),
        private(
            "transfer_subaccount_futures",
            &[
                ("email", EMAIL),
                ("asset", "USDT"),
                ("amount", "1"),
                ("type", "1"),
            ],
            "POST",
            "/sapi/v1/sub-account/futures/transfer",
        ),
        private(
            "transfer_subaccount_margin",
            &[
                ("email", EMAIL),
                ("asset", "USDT"),
                ("amount", "1"),
                ("type", "1"),
            ],
            "POST",
            "/sapi/v1/sub-account/margin/transfer",
        ),
        private(
            "get_subaccount_futures_transfer_history",
            &[("email", EMAIL), ("futuresType", "1")],
            "GET",
            "/sapi/v1/sub-account/futures/internalTransfer",
        ),
        private(
            "transfer_between_subaccount_futures",
            &[
                ("fromEmail", EMAIL),
                ("toEmail", "other@example.com"),
                ("futuresType", "1"),
                ("asset", "USDT"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/sub-account/futures/internalTransfer",
        ),
        private(
            "get_subaccount_spot_transfer_history",
            &[],
            "GET",
            "/sapi/v1/sub-account/sub/transfer/history",
        ),
        private(
            "get_subaccount_universal_transfer_history",
            &[],
            "GET",
            "/sapi/v1/sub-account/universalTransfer",
        ),
        private(
            "transfer_between_subaccounts",
            &[
                ("fromAccountType", "SPOT"),
                ("toAccountType", "USDT_FUTURE"),
                ("asset", "USDT"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/sub-account/universalTransfer",
        ),
        private(
            "get_subaccount_transfer_history",
            &[],
            "GET",
            "/sapi/v1/sub-account/transfer/subUserHistory",
        ),
        private(
            "transfer_subaccount_to_master",
            &[("asset", "USDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/sub-account/transfer/subToMaster",
        ),
        private(
            "transfer_subaccount_to_subaccount",
            &[("toEmail", EMAIL), ("asset", "USDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/sub-account/transfer/subToSub",
        ),
    ]);
}

#[test]
fn portfolio_margin_account_routes_match_official_paths() {
    assert_cases(&[
        private("get_pm_account", &[], "GET", "/papi/v1/account"),
        private("get_pm_balance", &[], "GET", "/papi/v1/balance"),
        private("get_pm_um_account", &[], "GET", "/papi/v1/um/account"),
        private("get_pm_cm_account", &[], "GET", "/papi/v1/cm/account"),
        private(
            "get_pm_um_position_risk",
            &[],
            "GET",
            "/papi/v1/um/positionRisk",
        ),
        private(
            "get_pm_cm_position_risk",
            &[],
            "GET",
            "/papi/v1/cm/positionRisk",
        ),
        private(
            "get_pm_um_account_config",
            &[],
            "GET",
            "/papi/v1/um/accountConfig",
        ),
        private(
            "get_pm_um_symbol_config",
            &[],
            "GET",
            "/papi/v1/um/symbolConfig",
        ),
        private(
            "get_pm_um_leverage_bracket",
            &[],
            "GET",
            "/papi/v1/um/leverageBracket",
        ),
        private(
            "get_pm_cm_leverage_bracket",
            &[],
            "GET",
            "/papi/v1/cm/leverageBracket",
        ),
        private(
            "get_pm_um_api_trading_status",
            &[],
            "GET",
            "/papi/v1/um/apiTradingStatus",
        ),
        private(
            "get_pm_um_adl_quantile",
            &[],
            "GET",
            "/papi/v1/um/adlQuantile",
        ),
        private(
            "get_pm_cm_adl_quantile",
            &[("product_symbol", "BTCUSD_PERP")],
            "GET",
            "/papi/v1/cm/adlQuantile",
        ),
        private(
            "get_pm_margin_max_borrowable",
            &[("asset", "USDT")],
            "GET",
            "/papi/v1/margin/maxBorrowable",
        ),
        private(
            "get_pm_um_force_orders",
            &[],
            "GET",
            "/papi/v1/um/forceOrders",
        ),
        private(
            "get_pm_cm_force_orders",
            &[],
            "GET",
            "/papi/v1/cm/forceOrders",
        ),
        private(
            "get_pm_margin_force_orders",
            &[],
            "GET",
            "/papi/v1/margin/forceOrders",
        ),
        private(
            "borrow_pm_margin",
            &[("asset", "USDT"), ("amount", "1")],
            "POST",
            "/papi/v1/marginLoan",
        ),
        private(
            "repay_pm_margin",
            &[("asset", "USDT"), ("amount", "1")],
            "POST",
            "/papi/v1/repayLoan",
        ),
        private(
            "repay_pm_margin_debt",
            &[("asset", "USDT")],
            "POST",
            "/papi/v1/margin/repay-debt",
        ),
        private(
            "set_pm_um_leverage",
            &[("product_symbol", SWAP), ("leverage", "5")],
            "POST",
            "/papi/v1/um/leverage",
        ),
        private(
            "set_pm_cm_leverage",
            &[("product_symbol", "BTCUSD_PERP"), ("leverage", "5")],
            "POST",
            "/papi/v1/cm/leverage",
        ),
        private(
            "get_pm_um_position_mode",
            &[],
            "GET",
            "/papi/v1/um/positionSide/dual",
        ),
        private(
            "get_pm_cm_position_mode",
            &[],
            "GET",
            "/papi/v1/cm/positionSide/dual",
        ),
        private(
            "set_pm_um_position_mode",
            &[("dualSidePosition", "true")],
            "POST",
            "/papi/v1/um/positionSide/dual",
        ),
        private(
            "set_pm_cm_position_mode",
            &[("dualSidePosition", "false")],
            "POST",
            "/papi/v1/cm/positionSide/dual",
        ),
    ]);
}

#[test]
fn portfolio_margin_trading_routes_match_official_paths() {
    const CM: &str = "BTCUSD_PERP";
    assert_cases(&[
        private(
            "place_pm_um_order",
            &[
                ("product_symbol", SWAP),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/papi/v1/um/order",
        ),
        private(
            "get_pm_um_order",
            &[("product_symbol", SWAP), ("orderId", "1")],
            "GET",
            "/papi/v1/um/order",
        ),
        private(
            "cancel_pm_um_order",
            &[("product_symbol", SWAP), ("orderId", "1")],
            "DELETE",
            "/papi/v1/um/order",
        ),
        private(
            "modify_pm_um_order",
            &[
                ("product_symbol", SWAP),
                ("orderId", "1"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "PUT",
            "/papi/v1/um/order",
        ),
        private(
            "get_pm_um_open_orders",
            &[],
            "GET",
            "/papi/v1/um/openOrders",
        ),
        private(
            "cancel_all_pm_um_orders",
            &[("product_symbol", SWAP)],
            "DELETE",
            "/papi/v1/um/allOpenOrders",
        ),
        private(
            "get_pm_um_all_orders",
            &[("product_symbol", SWAP)],
            "GET",
            "/papi/v1/um/allOrders",
        ),
        private(
            "get_pm_um_user_trades",
            &[("product_symbol", SWAP)],
            "GET",
            "/papi/v1/um/userTrades",
        ),
        private(
            "get_pm_um_order_amendments",
            &[("product_symbol", SWAP), ("orderId", "1")],
            "GET",
            "/papi/v1/um/orderAmendment",
        ),
        private(
            "place_pm_um_algo_order",
            &[
                ("product_symbol", SWAP),
                ("side", "SELL"),
                ("type", "STOP_MARKET"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
            ],
            "POST",
            "/papi/v1/um/algo/order",
        ),
        private(
            "get_pm_um_algo_order",
            &[("algoId", "1")],
            "GET",
            "/papi/v1/um/algo/algoOrder",
        ),
        private(
            "cancel_pm_um_algo_order",
            &[("algoId", "1")],
            "DELETE",
            "/papi/v1/um/algo/order",
        ),
        private(
            "cancel_all_pm_um_algo_orders",
            &[("product_symbol", SWAP)],
            "DELETE",
            "/papi/v1/um/algo/allOpenOrders",
        ),
        private(
            "get_pm_um_open_algo_orders",
            &[],
            "GET",
            "/papi/v1/um/algo/openAlgoOrders",
        ),
        private(
            "get_pm_um_algo_order_history",
            &[("product_symbol", SWAP)],
            "GET",
            "/papi/v1/um/algo/allAlgoOrders",
        ),
        private(
            "place_pm_cm_algo_order",
            &[
                ("product_symbol", CM),
                ("side", "SELL"),
                ("type", "STOP_MARKET"),
                ("quantity", "1"),
                ("triggerPrice", "90"),
            ],
            "POST",
            "/papi/v1/cm/algo/order",
        ),
        private(
            "get_pm_cm_algo_order",
            &[("algoId", "1")],
            "GET",
            "/papi/v1/cm/algo/algoOrder",
        ),
        private(
            "cancel_pm_cm_algo_order",
            &[("algoId", "1")],
            "DELETE",
            "/papi/v1/cm/algo/order",
        ),
        private(
            "cancel_all_pm_cm_algo_orders",
            &[("product_symbol", CM)],
            "DELETE",
            "/papi/v1/cm/algo/allOpenOrders",
        ),
        private(
            "get_pm_cm_open_algo_orders",
            &[],
            "GET",
            "/papi/v1/cm/algo/openAlgoOrders",
        ),
        private(
            "get_pm_cm_algo_order_history",
            &[("product_symbol", CM)],
            "GET",
            "/papi/v1/cm/algo/allAlgoOrders",
        ),
        private(
            "place_pm_cm_order",
            &[
                ("product_symbol", CM),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1"),
                ("price", "100"),
                ("timeInForce", "GTC"),
            ],
            "POST",
            "/papi/v1/cm/order",
        ),
        private(
            "get_pm_cm_order",
            &[("product_symbol", CM), ("orderId", "1")],
            "GET",
            "/papi/v1/cm/order",
        ),
        private(
            "cancel_pm_cm_order",
            &[("product_symbol", CM), ("orderId", "1")],
            "DELETE",
            "/papi/v1/cm/order",
        ),
        private(
            "modify_pm_cm_order",
            &[
                ("product_symbol", CM),
                ("orderId", "1"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "100"),
            ],
            "PUT",
            "/papi/v1/cm/order",
        ),
        private(
            "get_pm_cm_open_orders",
            &[],
            "GET",
            "/papi/v1/cm/openOrders",
        ),
        private(
            "cancel_all_pm_cm_orders",
            &[("product_symbol", CM)],
            "DELETE",
            "/papi/v1/cm/allOpenOrders",
        ),
        private(
            "get_pm_cm_all_orders",
            &[("product_symbol", CM)],
            "GET",
            "/papi/v1/cm/allOrders",
        ),
        private(
            "get_pm_cm_user_trades",
            &[("product_symbol", CM)],
            "GET",
            "/papi/v1/cm/userTrades",
        ),
        private(
            "get_pm_cm_order_amendments",
            &[("product_symbol", CM), ("orderId", "1")],
            "GET",
            "/papi/v1/cm/orderAmendment",
        ),
        private(
            "place_pm_cm_conditional_order",
            &[
                ("product_symbol", CM),
                ("side", "SELL"),
                ("strategyType", "STOP_MARKET"),
                ("quantity", "1"),
                ("stopPrice", "90"),
            ],
            "POST",
            "/papi/v1/cm/conditional/order",
        ),
        private(
            "cancel_pm_cm_conditional_order",
            &[("product_symbol", CM), ("strategyId", "1")],
            "DELETE",
            "/papi/v1/cm/conditional/order",
        ),
        private(
            "cancel_all_pm_cm_conditional_orders",
            &[("product_symbol", CM)],
            "DELETE",
            "/papi/v1/cm/conditional/allOpenOrders",
        ),
        private(
            "get_pm_cm_conditional_order",
            &[("product_symbol", CM), ("strategyId", "1")],
            "GET",
            "/papi/v1/cm/conditional/openOrder",
        ),
        private(
            "get_pm_cm_conditional_order_history",
            &[("product_symbol", CM), ("strategyId", "1")],
            "GET",
            "/papi/v1/cm/conditional/orderHistory",
        ),
        private(
            "get_pm_cm_open_conditional_orders",
            &[],
            "GET",
            "/papi/v1/cm/conditional/openOrders",
        ),
        private(
            "get_pm_cm_all_conditional_orders",
            &[],
            "GET",
            "/papi/v1/cm/conditional/allOrders",
        ),
        private(
            "place_pm_margin_order",
            &[
                ("product_symbol", SPOT),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("quantity", "1"),
            ],
            "POST",
            "/papi/v1/margin/order",
        ),
        private(
            "get_pm_margin_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "GET",
            "/papi/v1/margin/order",
        ),
        private(
            "cancel_pm_margin_order",
            &[("product_symbol", SPOT), ("orderId", "1")],
            "DELETE",
            "/papi/v1/margin/order",
        ),
        private(
            "get_pm_margin_open_orders",
            &[("product_symbol", SPOT)],
            "GET",
            "/papi/v1/margin/openOrders",
        ),
        private(
            "cancel_all_pm_margin_orders",
            &[("product_symbol", SPOT)],
            "DELETE",
            "/papi/v1/margin/allOpenOrders",
        ),
        private(
            "get_pm_margin_all_orders",
            &[("product_symbol", SPOT)],
            "GET",
            "/papi/v1/margin/allOrders",
        ),
        private(
            "get_pm_margin_trades",
            &[("product_symbol", SPOT)],
            "GET",
            "/papi/v1/margin/myTrades",
        ),
        private(
            "place_pm_margin_oco",
            &[
                ("product_symbol", SPOT),
                ("side", "SELL"),
                ("quantity", "1"),
                ("price", "110"),
                ("stopPrice", "90"),
            ],
            "POST",
            "/papi/v1/margin/order/oco",
        ),
        private(
            "get_pm_margin_oco",
            &[("orderListId", "1")],
            "GET",
            "/papi/v1/margin/orderList",
        ),
        private(
            "cancel_pm_margin_oco",
            &[("product_symbol", SPOT), ("orderListId", "1")],
            "DELETE",
            "/papi/v1/margin/orderList",
        ),
        private(
            "get_pm_margin_open_oco",
            &[],
            "GET",
            "/papi/v1/margin/openOrderList",
        ),
        private(
            "get_pm_margin_all_oco",
            &[],
            "GET",
            "/papi/v1/margin/allOrderList",
        ),
    ]);
}

#[test]
fn trading_controls_use_documented_routes() {
    assert_cases(&[
        private(
            "create_coin_futures_listen_key",
            &[],
            "POST",
            "/dapi/v1/listenKey",
        ),
        private(
            "keep_alive_coin_futures_listen_key",
            &[],
            "PUT",
            "/dapi/v1/listenKey",
        ),
        private(
            "close_coin_futures_listen_key",
            &[],
            "DELETE",
            "/dapi/v1/listenKey",
        ),
        private("create_pm_listen_key", &[], "POST", "/papi/v1/listenKey"),
        private("keep_alive_pm_listen_key", &[], "PUT", "/papi/v1/listenKey"),
        private("close_pm_listen_key", &[], "DELETE", "/papi/v1/listenKey"),
        private(
            "cancel_replace_spot_order",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("side", "BUY"),
                ("type", "MARKET"),
                ("cancelReplaceMode", "STOP_ON_FAILURE"),
                ("quantity", "1"),
                ("cancelOrderId", "123"),
            ],
            "POST",
            "/api/v3/order/cancelReplace",
        ),
        private(
            "place_futures_batch_orders",
            &[(
                "batchOrders",
                "[{\"product_symbol\":\"BTC-USDT-SWAP\",\"side\":\"BUY\",\"quantity\":\"1\",\"type\":\"MARKET\"}]",
            )],
            "POST",
            "/fapi/v1/batchOrders",
        ),
        private(
            "amend_futures_batch_orders",
            &[(
                "batchOrders",
                "[{\"product_symbol\":\"BTC-USDT-SWAP\",\"side\":\"BUY\",\"quantity\":\"1\",\"priceMatch\":\"QUEUE\",\"orderId\":1}]",
            )],
            "PUT",
            "/fapi/v1/batchOrders",
        ),
        private(
            "cancel_futures_batch_orders",
            &[
                ("product_symbol", "BTC-USDT-SWAP"),
                ("orderIdList", "[1,2]"),
            ],
            "DELETE",
            "/fapi/v1/batchOrders",
        ),
        private(
            "place_coin_futures_batch_orders",
            &[(
                "batchOrders",
                "[{\"symbol\":\"BTCUSD_PERP\",\"side\":\"BUY\",\"quantity\":\"1\",\"type\":\"MARKET\"}]",
            )],
            "POST",
            "/dapi/v1/batchOrders",
        ),
        private(
            "amend_coin_futures_batch_orders",
            &[(
                "batchOrders",
                "[{\"symbol\":\"BTCUSD_PERP\",\"side\":\"BUY\",\"quantity\":\"1\",\"priceMatch\":\"QUEUE\",\"orderId\":1}]",
            )],
            "PUT",
            "/dapi/v1/batchOrders",
        ),
        private(
            "cancel_coin_futures_batch_orders",
            &[("symbol", "BTCUSD_PERP"), ("orderIdList", "[1,2]")],
            "DELETE",
            "/dapi/v1/batchOrders",
        ),
        private(
            "get_spot_order_list",
            &[("orderListId", "1")],
            "GET",
            "/api/v3/orderList",
        ),
        private(
            "get_spot_all_order_lists",
            &[("limit", "20")],
            "GET",
            "/api/v3/allOrderList",
        ),
        private(
            "get_spot_open_order_lists",
            &[],
            "GET",
            "/api/v3/openOrderList",
        ),
        private(
            "cancel_spot_order_list",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("listClientOrderId", "list-1"),
            ],
            "DELETE",
            "/api/v3/orderList",
        ),
        private(
            "amend_spot_order_keep_priority",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("newQty", "0.1"),
                ("orderId", "1"),
                ("recvWindow", "5000.125"),
            ],
            "PUT",
            "/api/v3/order/amend/keepPriority",
        ),
        private(
            "get_futures_position_mode",
            &[],
            "GET",
            "/fapi/v1/positionSide/dual",
        ),
        private(
            "set_futures_position_mode",
            &[("dualSidePosition", "true")],
            "POST",
            "/fapi/v1/positionSide/dual",
        ),
        private(
            "set_futures_margin_type",
            &[
                ("product_symbol", "BTC-USDT-SWAP"),
                ("marginType", "ISOLATED"),
            ],
            "POST",
            "/fapi/v1/marginType",
        ),
        private(
            "set_futures_cancel_countdown",
            &[("product_symbol", "BTC-USDT-SWAP"), ("countdownTime", "0")],
            "POST",
            "/fapi/v1/countdownCancelAll",
        ),
        private(
            "get_futures_leverage_brackets",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/leverageBracket",
        ),
        private(
            "amend_futures_order",
            &[
                ("product_symbol", "BTC-USDT-SWAP"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "60000"),
                ("orderId", "42"),
            ],
            "PUT",
            "/fapi/v1/order",
        ),
        private(
            "get_coin_futures_position_mode",
            &[],
            "GET",
            "/dapi/v1/positionSide/dual",
        ),
        private(
            "set_coin_futures_position_mode",
            &[("dualSidePosition", "true")],
            "POST",
            "/dapi/v1/positionSide/dual",
        ),
        private(
            "set_coin_futures_margin_type",
            &[("symbol", "BTCUSD_PERP"), ("marginType", "ISOLATED")],
            "POST",
            "/dapi/v1/marginType",
        ),
        private(
            "set_coin_futures_cancel_countdown",
            &[("symbol", "BTCUSD_PERP"), ("countdownTime", "0")],
            "POST",
            "/dapi/v1/countdownCancelAll",
        ),
        private(
            "get_coin_futures_leverage_brackets",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v2/leverageBracket",
        ),
        private(
            "amend_coin_futures_order",
            &[
                ("symbol", "BTCUSD_PERP"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "60000"),
                ("orderId", "42"),
            ],
            "PUT",
            "/dapi/v1/order",
        ),
        private(
            "set_coin_futures_leverage",
            &[("symbol", "BTCUSD_PERP"), ("leverage", "5")],
            "POST",
            "/dapi/v1/leverage",
        ),
        private(
            "get_coin_futures_pair_leverage_brackets",
            &[("pair", "BTCUSD")],
            "GET",
            "/dapi/v1/leverageBracket",
        ),
        private(
            "get_coin_futures_all_orders",
            &[("symbol", "BTCUSD_PERP"), ("limit", "20")],
            "GET",
            "/dapi/v1/allOrders",
        ),
        private(
            "get_coin_futures_account_trades",
            &[("symbol", "BTCUSD_PERP"), ("limit", "20")],
            "GET",
            "/dapi/v1/userTrades",
        ),
    ]);
}

#[test]
fn additional_risk_endpoints_use_documented_routes() {
    assert_cases(&[
        private(
            "get_coin_futures_income_history",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/income",
        ),
        private(
            "get_coin_futures_commission_rate",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/commissionRate",
        ),
        public(
            "get_coin_futures_aggregate_trades",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/aggTrades",
        ),
        public(
            "get_coin_futures_continuous_klines",
            &[
                ("pair", "BTCUSD"),
                ("contractType", "PERPETUAL"),
                ("interval", "1m"),
            ],
            "GET",
            "/dapi/v1/continuousKlines",
        ),
        public(
            "get_coin_futures_funding_info",
            &[],
            "GET",
            "/dapi/v1/fundingInfo",
        ),
        public(
            "get_coin_futures_index_price_klines",
            &[("pair", "BTCUSD"), ("interval", "1m")],
            "GET",
            "/dapi/v1/indexPriceKlines",
        ),
        public(
            "get_coin_futures_mark_price_klines",
            &[("symbol", "BTCUSD_PERP"), ("interval", "1m")],
            "GET",
            "/dapi/v1/markPriceKlines",
        ),
        public(
            "get_coin_futures_open_interest",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/openInterest",
        ),
        public(
            "get_coin_futures_premium_index_klines",
            &[("symbol", "BTCUSD_PERP"), ("interval", "1m")],
            "GET",
            "/dapi/v1/premiumIndexKlines",
        ),
        public(
            "get_coin_futures_book_ticker",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/ticker/bookTicker",
        ),
        public(
            "get_coin_futures_24h_ticker",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/ticker/24hr",
        ),
        private(
            "adjust_coin_futures_position_margin",
            &[("symbol", "BTCUSD_PERP"), ("amount", "1.25"), ("type", "1")],
            "POST",
            "/dapi/v1/positionMargin",
        ),
        private(
            "get_coin_futures_adl_quantiles",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/adlQuantile",
        ),
        private(
            "get_coin_futures_force_orders",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/forceOrders",
        ),
        private(
            "get_pm_coin_income_history",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/papi/v1/cm/income",
        ),
        private(
            "get_pm_margin_interest_history",
            &[("recvWindow", "5000")],
            "GET",
            "/papi/v1/margin/marginInterestHistory",
        ),
        private(
            "get_pm_futures_income_history",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/papi/v1/um/income",
        ),
        private(
            "get_pm_coin_commission_rate",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/papi/v1/cm/commissionRate",
        ),
        private(
            "get_pm_futures_commission_rate",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/papi/v1/um/commissionRate",
        ),
        private(
            "get_pm_margin_loan_records",
            &[("asset", "USDT"), ("txId", "1")],
            "GET",
            "/papi/v1/margin/marginLoan",
        ),
        private(
            "get_pm_margin_transferable_amount",
            &[("asset", "USDT")],
            "GET",
            "/papi/v1/margin/maxWithdraw",
        ),
        private(
            "get_pm_margin_repayment_records",
            &[("asset", "USDT"), ("txId", "1")],
            "GET",
            "/papi/v1/margin/repayLoan",
        ),
        private(
            "get_pm_order_rate_limits",
            &[("recvWindow", "5000")],
            "GET",
            "/papi/v1/rateLimit/order",
        ),
        private(
            "get_futures_account_config",
            &[("recvWindow", "5000")],
            "GET",
            "/fapi/v1/accountConfig",
        ),
        private(
            "get_futures_trading_status",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/apiTradingStatus",
        ),
        private(
            "get_futures_multi_assets_mode",
            &[("recvWindow", "5000")],
            "GET",
            "/fapi/v1/multiAssetsMargin",
        ),
        private(
            "get_futures_order_rate_limits",
            &[("recvWindow", "5000")],
            "GET",
            "/fapi/v1/rateLimit/order",
        ),
        private(
            "get_futures_symbol_config",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/symbolConfig",
        ),
        public(
            "get_futures_aggregate_trades",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/aggTrades",
        ),
        public(
            "get_futures_continuous_klines",
            &[
                ("pair", "BTCUSDT"),
                ("contractType", "PERPETUAL"),
                ("interval", "1m"),
            ],
            "GET",
            "/fapi/v1/continuousKlines",
        ),
        // Binance's USD-M connector lists 1s for continuous klines only.
        public(
            "get_futures_continuous_klines",
            &[
                ("pair", "BTCUSDT"),
                ("contractType", "PERPETUAL"),
                ("interval", "1s"),
            ],
            "GET",
            "/fapi/v1/continuousKlines",
        ),
        public(
            "get_futures_funding_info",
            &[],
            "GET",
            "/fapi/v1/fundingInfo",
        ),
        public(
            "get_futures_index_price_klines",
            &[("pair", "BTCUSDT"), ("interval", "1m")],
            "GET",
            "/fapi/v1/indexPriceKlines",
        ),
        public(
            "get_futures_mark_price_klines",
            &[("product_symbol", "BTC-USDT-SWAP"), ("interval", "1m")],
            "GET",
            "/fapi/v1/markPriceKlines",
        ),
        public(
            "get_futures_premium_index_klines",
            &[("product_symbol", "BTC-USDT-SWAP"), ("interval", "1m")],
            "GET",
            "/fapi/v1/premiumIndexKlines",
        ),
        public(
            "get_futures_recent_trades",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/trades",
        ),
        public(
            "get_futures_price_ticker_v1",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/ticker/price",
        ),
        public(
            "get_futures_price_ticker",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v2/ticker/price",
        ),
        public(
            "get_futures_24h_ticker",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/ticker/24hr",
        ),
        private(
            "set_futures_multi_assets_mode",
            &[("multiAssetsMargin", "true")],
            "POST",
            "/fapi/v1/multiAssetsMargin",
        ),
        private(
            "adjust_futures_position_margin",
            &[
                ("product_symbol", "BTC-USDT-SWAP"),
                ("amount", "1.25"),
                ("type", "1"),
            ],
            "POST",
            "/fapi/v1/positionMargin",
        ),
        private(
            "get_futures_adl_quantiles",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/adlQuantile",
        ),
        private(
            "get_futures_force_orders",
            &[("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/fapi/v1/forceOrders",
        ),
        private(
            "get_margin_risk_coefficients",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/margin/tradeCoeff",
        ),
        private(
            "get_margin_capital_flow",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/margin/capital-flow",
        ),
        private(
            "get_margin_capital_flow_v2",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("type", "SMALL_CONVERT"),
            ],
            "GET",
            "/sapi/v2/margin/capital-flow",
        ),
        public(
            "get_margin_delist_schedule",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/margin/delist-schedule",
        ),
        private(
            "get_margin_liquidation_records",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/margin/forceLiquidationRec",
        ),
        private(
            "cancel_margin_order_list",
            &[("product_symbol", "BTC-USDT-SPOT"), ("orderListId", "1")],
            "DELETE",
            "/sapi/v1/margin/orderList",
        ),
        private(
            "get_margin_order_rate_limits",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/margin/rateLimit/order",
        ),
        private(
            "get_margin_all_order_lists",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/margin/allOrderList",
        ),
        private(
            "get_margin_order_list",
            &[("orderListId", "1")],
            "GET",
            "/sapi/v1/margin/orderList",
        ),
        private(
            "get_margin_open_order_lists",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/margin/openOrderList",
        ),
        private(
            "get_margin_open_oto_order_lists",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/margin/oto/openOrderList",
        ),
        private(
            "close_margin_listen_key",
            &[],
            "DELETE",
            "/sapi/v1/margin/listen-key",
        ),
        private(
            "keep_alive_margin_listen_key",
            &[("listenKey", "listen-token")],
            "PUT",
            "/sapi/v1/margin/listen-key",
        ),
        private(
            "create_margin_listen_key",
            &[],
            "POST",
            "/sapi/v1/margin/listen-key",
        ),
        private(
            "close_margin_listen_key_v2",
            &[],
            "DELETE",
            "/sapi/v2/margin/listen-key",
        ),
        private(
            "keep_alive_margin_listen_key_v2",
            &[],
            "PUT",
            "/sapi/v2/margin/listen-key",
        ),
        private(
            "create_margin_listen_key_v2",
            &[],
            "POST",
            "/sapi/v2/margin/listen-key",
        ),
        public(
            "get_spot_aggregate_trades",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/api/v3/aggTrades",
        ),
        public(
            "get_spot_average_price",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/api/v3/avgPrice",
        ),
        public(
            "get_spot_24h_ticker",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/api/v3/ticker/24hr",
        ),
        public(
            "get_spot_book_ticker",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/api/v3/ticker/bookTicker",
        ),
        private(
            "get_account_trading_status",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/account/apiTradingStatus",
        ),
        private(
            "get_account_status",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/account/status",
        ),
        private(
            "get_api_key_permissions",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/account/apiRestrictions",
        ),
        private(
            "get_spot_trade_fees",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/asset/tradeFee",
        ),
        private(
            "get_user_assets",
            &[("recvWindow", "5000")],
            "POST",
            "/sapi/v3/asset/getUserAsset",
        ),
        private(
            "get_coin_network_config",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/capital/config/getall",
        ),
        private(
            "get_deposit_address",
            &[("coin", "BTC")],
            "GET",
            "/sapi/v1/capital/deposit/address",
        ),
        private(
            "get_deposit_history",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/capital/deposit/hisrec",
        ),
        public(
            "get_spot_delist_schedule",
            &[("recvWindow", "5000")],
            "GET",
            "/sapi/v1/spot/delist-schedule",
        ),
        public("get_system_status", &[], "GET", "/sapi/v1/system/status"),
    ]);
}

#[test]
fn new_order_lists_use_documented_routes() {
    assert_cases(&[
        private(
            "place_margin_oco",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("side", "SELL"),
                ("quantity", "1"),
                ("price", "110"),
                ("stopPrice", "90"),
            ],
            "POST",
            "/sapi/v1/margin/order/oco",
        ),
        private(
            "place_margin_oto",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("workingIcebergQty", "0.5"),
                ("pendingType", "MARKET"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
                ("workingTimeInForce", "GTC"),
            ],
            "POST",
            "/sapi/v1/margin/order/oto",
        ),
        private(
            "place_margin_otoco",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("pendingSide", "SELL"),
                ("pendingQuantity", "1"),
                ("pendingAboveType", "LIMIT_MAKER"),
                ("workingTimeInForce", "GTC"),
                ("pendingAbovePrice", "110"),
                ("pendingBelowType", "STOP_LOSS"),
                ("pendingBelowStopPrice", "90"),
            ],
            "POST",
            "/sapi/v1/margin/order/otoco",
        ),
        private(
            "place_spot_opo",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("pendingType", "MARKET"),
                ("pendingSide", "SELL"),
                ("workingTimeInForce", "GTC"),
            ],
            "POST",
            "/api/v3/orderList/opo",
        ),
        private(
            "place_spot_opoco",
            &[
                ("product_symbol", "BTC-USDT-SPOT"),
                ("workingType", "LIMIT"),
                ("workingSide", "BUY"),
                ("workingPrice", "100"),
                ("workingQuantity", "1"),
                ("pendingSide", "SELL"),
                ("pendingAboveType", "LIMIT_MAKER"),
                ("workingTimeInForce", "GTC"),
                ("pendingAbovePrice", "110"),
                ("pendingBelowType", "STOP_LOSS"),
                ("pendingBelowStopPrice", "90"),
            ],
            "POST",
            "/api/v3/orderList/opoco",
        ),
    ]);
}

#[test]
fn remaining_account_and_market_endpoints_use_documented_routes() {
    assert_cases(&[
        private(
            "get_coin_futures_download_id_for_futures_order_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/dapi/v1/order/asyn",
        ),
        private(
            "get_coin_futures_download_id_for_futures_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/dapi/v1/trade/asyn",
        ),
        private(
            "get_coin_futures_download_id_for_futures_transaction_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/dapi/v1/income/asyn",
        ),
        private(
            "get_coin_futures_futures_order_history_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/dapi/v1/order/asyn/id",
        ),
        private(
            "get_coin_futures_futures_trade_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/dapi/v1/trade/asyn/id",
        ),
        private(
            "get_coin_futures_futures_transaction_history_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/dapi/v1/income/asyn/id",
        ),
        public(
            "coin_futures_old_trades_lookup",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/historicalTrades",
        ),
        public(
            "query_coin_futures_index_price_constituents",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/constituents",
        ),
        public(
            "coin_futures_taker_buy_sell_volume",
            &[
                ("pair", "BTCUSD"),
                ("contractType", "ALL"),
                ("period", "5m"),
            ],
            "GET",
            "/futures/data/takerBuySellVol",
        ),
        public(
            "get_coin_futures_basis",
            &[
                ("pair", "BTCUSD"),
                ("contractType", "PERPETUAL"),
                ("period", "5m"),
            ],
            "GET",
            "/futures/data/basis",
        ),
        public(
            "get_coin_futures_open_interest_history",
            &[("pair", "BTCUSD"), ("period", "5m")],
            "GET",
            "/futures/data/openInterestHist",
        ),
        public(
            "get_coin_futures_global_long_short_account_ratio",
            &[("pair", "BTCUSD"), ("period", "5m")],
            "GET",
            "/futures/data/globalLongShortAccountRatio",
        ),
        public(
            "get_coin_futures_top_long_short_account_ratio",
            &[("pair", "BTCUSD"), ("period", "5m")],
            "GET",
            "/futures/data/topLongShortAccountRatio",
        ),
        public(
            "get_coin_futures_top_long_short_position_ratio",
            &[("pair", "BTCUSD"), ("period", "5m")],
            "GET",
            "/futures/data/topLongShortPositionRatio",
        ),
        public(
            "coin_futures_test_connectivity",
            &[],
            "GET",
            "/dapi/v1/ping",
        ),
        private(
            "get_coin_futures_order_modify_history",
            &[("symbol", "BTCUSD_PERP"), ("orderId", "1")],
            "GET",
            "/dapi/v1/orderAmendment",
        ),
        private(
            "get_coin_futures_position_margin_change_history",
            &[("symbol", "BTCUSD_PERP")],
            "GET",
            "/dapi/v1/positionMargin/history",
        ),
        private(
            "query_coin_futures_current_open_order",
            &[("symbol", "BTCUSD_PERP"), ("orderId", "123")],
            "GET",
            "/dapi/v1/openOrder",
        ),
        private(
            "pm_bnb_transfer",
            &[("amount", "1.25"), ("transferSide", "TO_UM")],
            "POST",
            "/papi/v1/bnb-transfer",
        ),
        private(
            "change_pm_auto_repay_futures_status",
            &[("autoRepay", "true")],
            "POST",
            "/papi/v1/repay-futures-switch",
        ),
        private(
            "pm_fund_auto_collection",
            &[],
            "POST",
            "/papi/v1/auto-collection",
        ),
        private(
            "pm_fund_collection_by_asset",
            &[("asset", "USDT")],
            "POST",
            "/papi/v1/asset-collection",
        ),
        private(
            "get_pm_auto_repay_futures_status",
            &[],
            "GET",
            "/papi/v1/repay-futures-switch",
        ),
        private(
            "get_pm_download_id_for_um_futures_order_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/um/order/asyn",
        ),
        private(
            "get_pm_download_id_for_cm_futures_order_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/cm/order/asyn",
        ),
        private(
            "get_pm_download_id_for_um_futures_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/um/trade/asyn",
        ),
        private(
            "get_pm_download_id_for_cm_futures_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/cm/trade/asyn",
        ),
        private(
            "get_pm_download_id_for_um_futures_transaction_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/um/income/asyn",
        ),
        private(
            "get_pm_download_id_for_cm_futures_transaction_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/cm/income/asyn",
        ),
        private(
            "get_pm_um_account_detail_v2",
            &[],
            "GET",
            "/papi/v2/um/account",
        ),
        private(
            "get_pm_um_futures_order_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/um/order/asyn/id",
        ),
        private(
            "get_pm_cm_futures_order_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/cm/order/asyn/id",
        ),
        private(
            "get_pm_um_futures_trade_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/um/trade/asyn/id",
        ),
        private(
            "get_pm_cm_futures_trade_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/cm/trade/asyn/id",
        ),
        private(
            "get_pm_um_futures_transaction_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/um/income/asyn/id",
        ),
        private(
            "get_pm_cm_futures_transaction_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/papi/v1/cm/income/asyn/id",
        ),
        private(
            "query_pm_portfolio_margin_negative_balance_interest_history",
            &[],
            "GET",
            "/papi/v1/portfolio/interest-history",
        ),
        private(
            "query_pm_user_negative_balance_auto_exchange_record",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/papi/v1/portfolio/negative-balance-exchange-record",
        ),
        private(
            "repay_pm_futures_negative_balance",
            &[],
            "POST",
            "/papi/v1/repay-futures-negative-balance",
        ),
        public("pm_test_connectivity", &[], "GET", "/papi/v1/ping"),
        private(
            "pm_futures_tradfi_perps_contract",
            &[],
            "POST",
            "/papi/v1/um/stock/contract",
        ),
        private(
            "get_pm_um_futures_bnb_burn_status",
            &[],
            "GET",
            "/papi/v1/um/feeBurn",
        ),
        private(
            "query_pm_current_cm_open_order",
            &[("symbol", "BTCUSD_PERP"), ("orderId", "123")],
            "GET",
            "/papi/v1/cm/openOrder",
        ),
        private(
            "query_pm_current_um_open_order",
            &[("symbol", "BTCUSDT"), ("orderId", "123")],
            "GET",
            "/papi/v1/um/openOrder",
        ),
        private(
            "toggle_pm_bnb_burn_on_um_futures_trade",
            &[("feeBurn", "true")],
            "POST",
            "/papi/v1/um/feeBurn",
        ),
        private(
            "get_futures_bnb_burn_status",
            &[],
            "GET",
            "/fapi/v1/feeBurn",
        ),
        private(
            "get_futures_download_id_for_futures_order_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/fapi/v1/order/asyn",
        ),
        private(
            "get_futures_download_id_for_futures_trade_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/fapi/v1/trade/asyn",
        ),
        private(
            "get_futures_download_id_for_futures_transaction_history",
            &[("startTime", "1700000000000"), ("endTime", "1700000010000")],
            "GET",
            "/fapi/v1/income/asyn",
        ),
        private(
            "get_futures_futures_order_history_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/fapi/v1/order/asyn/id",
        ),
        private(
            "get_futures_futures_trade_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/fapi/v1/trade/asyn/id",
        ),
        private(
            "get_futures_futures_transaction_history_download_link_by_id",
            &[("downloadId", "example")],
            "GET",
            "/fapi/v1/income/asyn/id",
        ),
        private(
            "toggle_futures_bnb_burn_on_futures_trade",
            &[("feeBurn", "true")],
            "POST",
            "/fapi/v1/feeBurn",
        ),
        private(
            "futures_accept_the_offered_quote",
            &[("quoteId", "example")],
            "POST",
            "/fapi/v1/convert/acceptQuote",
        ),
        public(
            "futures_list_all_convert_pairs",
            &[],
            "GET",
            "/fapi/v1/convert/exchangeInfo",
        ),
        private(
            "futures_order_status",
            &[("orderId", "123")],
            "GET",
            "/fapi/v1/convert/orderStatus",
        ),
        private(
            "futures_send_quote_request",
            &[
                ("fromAsset", "USDT"),
                ("toAsset", "USDC"),
                ("fromAmount", "1.25"),
            ],
            "POST",
            "/fapi/v1/convert/getQuote",
        ),
        public("futures_adl_risk", &[], "GET", "/fapi/v1/symbolAdlRisk"),
        public("futures_asset_index", &[], "GET", "/fapi/v1/assetIndex"),
        public(
            "futures_composite_index_symbol_information",
            &[],
            "GET",
            "/fapi/v1/indexInfo",
        ),
        public(
            "futures_old_trades_lookup",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/fapi/v1/historicalTrades",
        ),
        public(
            "futures_quarterly_contract_settlement_price",
            &[("pair", "BTCUSDT")],
            "GET",
            "/futures/data/delivery-price",
        ),
        public(
            "query_futures_index_price_constituents",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/fapi/v1/constituents",
        ),
        public(
            "query_futures_insurance_fund_balance_snapshot",
            &[],
            "GET",
            "/fapi/v1/insuranceBalance",
        ),
        public(
            "futures_rpi_order_book",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/fapi/v1/rpiDepth",
        ),
        public("futures_test_connectivity", &[], "GET", "/fapi/v1/ping"),
        public(
            "futures_trading_schedule",
            &[],
            "GET",
            "/fapi/v1/tradingSchedule",
        ),
        private(
            "futures_classic_portfolio_margin_account_information",
            &[("asset", "USDT")],
            "GET",
            "/fapi/v1/pmAccountInfo",
        ),
        private(
            "sign_futures_tradfi_perps_contract",
            &[],
            "POST",
            "/fapi/v1/stock/contract",
        ),
        private(
            "get_futures_order_modify_history",
            &[("symbol", "BTCUSDT"), ("orderId", "1")],
            "GET",
            "/fapi/v1/orderAmendment",
        ),
        private(
            "get_futures_position_margin_change_history",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/fapi/v1/positionMargin/history",
        ),
        private(
            "adjust_margin_cross_margin_max_leverage",
            &[("maxLeverage", "5")],
            "POST",
            "/sapi/v1/margin/max-leverage",
        ),
        private("get_margin_bnb_burn_status", &[], "GET", "/sapi/v1/bnbBurn"),
        private(
            "query_margin_cross_margin_fee_data",
            &[],
            "GET",
            "/sapi/v1/margin/crossMarginData",
        ),
        private(
            "query_margin_enabled_isolated_margin_account_limit",
            &[],
            "GET",
            "/sapi/v1/margin/isolated/accountLimit",
        ),
        private(
            "query_margin_isolated_margin_fee_data",
            &[],
            "GET",
            "/sapi/v1/margin/isolatedMarginData",
        ),
        private(
            "get_margin_future_hourly_interest_rate",
            &[("assets", "USDT,BTC"), ("isIsolated", "TRUE")],
            "GET",
            "/sapi/v1/margin/next-hourly-interest-rate",
        ),
        private(
            "query_margin_margin_interest_rate_history",
            &[("asset", "USDT")],
            "GET",
            "/sapi/v1/margin/interestRateHistory",
        ),
        public(
            "margin_cross_margin_collateral_ratio",
            &[],
            "GET",
            "/sapi/v1/margin/crossMarginCollateralRatio",
        ),
        public(
            "get_margin_limit_price_pairs",
            &[],
            "GET",
            "/sapi/v1/margin/limit-price-pairs",
        ),
        public(
            "get_margin_list_schedule",
            &[],
            "GET",
            "/sapi/v1/margin/list-schedule",
        ),
        public(
            "get_margin_margin_asset_risk_based_liquidation_ratio",
            &[],
            "GET",
            "/sapi/v1/margin/risk-based-liquidation-ratio",
        ),
        public(
            "get_margin_margin_restricted_assets",
            &[],
            "GET",
            "/sapi/v1/margin/restricted-asset",
        ),
        private(
            "query_margin_isolated_margin_tier_data",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/sapi/v1/margin/isolatedMarginTier",
        ),
        public(
            "query_margin_liability_coin_leverage_bracket_in_cross_margin_pro_mode",
            &[],
            "GET",
            "/sapi/v1/margin/leverageBracket",
        ),
        private(
            "query_margin_margin_available_inventory",
            &[("type", "MARGIN")],
            "GET",
            "/sapi/v1/margin/available-inventory",
        ),
        private(
            "create_margin_special_key",
            &[("apiName", "example")],
            "POST",
            "/sapi/v1/margin/apiKey",
        ),
        private(
            "delete_margin_special_key",
            &[],
            "DELETE",
            "/sapi/v1/margin/apiKey",
        ),
        private(
            "edit_margin_ip_for_special_key",
            &[("ip", "127.0.0.1")],
            "PUT",
            "/sapi/v1/margin/apiKey/ip",
        ),
        private(
            "margin_exit_special_key_mode",
            &[],
            "POST",
            "/sapi/v1/margin/exit-special-key-mode",
        ),
        private(
            "get_margin_small_liability_exchange_coin_list",
            &[],
            "GET",
            "/sapi/v1/margin/exchange-small-liability",
        ),
        private(
            "get_margin_small_liability_exchange_history",
            &[("current", "1"), ("size", "1")],
            "GET",
            "/sapi/v1/margin/exchange-small-liability-history",
        ),
        private(
            "margin_liquidation_loan_repay",
            &[("asset", "USDT"), ("amount", "1.25")],
            "POST",
            "/sapi/v1/margin/liquidation-loan/repay",
        ),
        private(
            "liquidate_margin_account",
            &[("type", "MARGIN")],
            "POST",
            "/sapi/v1/margin/manual-liquidation",
        ),
        private(
            "query_margin_liquidation_loan",
            &[],
            "GET",
            "/sapi/v1/margin/liquidation-loan",
        ),
        private(
            "query_margin_liquidation_loan_repay_history",
            &[],
            "GET",
            "/sapi/v1/margin/liquidation-loan/repay-history",
        ),
        private(
            "query_margin_prevented_matches",
            &[("symbol", "BTCUSDT"), ("orderId", "123")],
            "GET",
            "/sapi/v1/margin/myPreventedMatches",
        ),
        private(
            "query_margin_special_key",
            &[("apiKey", "key-1")],
            "GET",
            "/sapi/v1/margin/apiKey",
        ),
        private(
            "query_margin_special_key_list",
            &[],
            "GET",
            "/sapi/v1/margin/api-key-list",
        ),
        private(
            "margin_small_liability_exchange",
            &[("assetNames", "USDT")],
            "POST",
            "/sapi/v1/margin/exchange-small-liability",
        ),
        private(
            "get_margin_cross_margin_transfer_history",
            &[],
            "GET",
            "/sapi/v1/margin/transfer",
        ),
        private(
            "spot_my_filters",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/api/v3/myFilters",
        ),
        private(
            "spot_order_amendments",
            &[("symbol", "BTCUSDT"), ("orderId", "1")],
            "GET",
            "/api/v3/order/amendments",
        ),
        public("spot_execution_rules", &[], "GET", "/api/v3/executionRules"),
        public("spot_ping", &[], "GET", "/api/v3/ping"),
        public(
            "spot_historical_block_trades",
            &[("symbol", "BTCUSDT"), ("fromId", "1")],
            "GET",
            "/api/v3/historicalBlockTrades",
        ),
        public(
            "spot_historical_trades",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/api/v3/historicalTrades",
        ),
        public(
            "spot_reference_price",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/api/v3/referencePrice",
        ),
        public(
            "spot_reference_price_calculation",
            &[("symbol", "BTCUSDT")],
            "GET",
            "/api/v3/referencePrice/calculation",
        ),
        public("spot_ticker", &[], "GET", "/api/v3/ticker"),
        public(
            "spot_ticker_trading_day",
            &[],
            "GET",
            "/api/v3/ticker/tradingDay",
        ),
        // CANCEL_ONLY joined the symbol status enum on 2026-07-07.
        public(
            "spot_ticker_trading_day",
            &[("symbolStatus", "CANCEL_ONLY")],
            "GET",
            "/api/v3/ticker/tradingDay",
        ),
        public(
            "get_spot_24h_ticker",
            &[("symbolStatus", "CANCEL_ONLY")],
            "GET",
            "/api/v3/ticker/24hr",
        ),
        public(
            "spot_ui_klines",
            &[("symbol", "BTCUSDT"), ("interval", "1s")],
            "GET",
            "/api/v3/uiKlines",
        ),
        private(
            "place_spot_sor_order",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1.25"),
                ("timeInForce", "GTC"),
                ("price", "50000"),
            ],
            "POST",
            "/api/v3/sor/order",
        ),
        private(
            "test_spot_sor_order",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("quantity", "1.25"),
                ("timeInForce", "GTC"),
                ("price", "50000"),
            ],
            "POST",
            "/api/v3/sor/order/test",
        ),
        private("wallet_account_info", &[], "GET", "/sapi/v1/account/info"),
        private(
            "wallet_daily_account_snapshot",
            &[("type", "SPOT")],
            "GET",
            "/sapi/v1/accountSnapshot",
        ),
        private(
            "wallet_asset_detail",
            &[],
            "GET",
            "/sapi/v1/asset/assetDetail",
        ),
        private(
            "wallet_asset_dividend_record",
            &[],
            "GET",
            "/sapi/v1/asset/assetDividend",
        ),
        private(
            "wallet_dust_convertible_assets",
            &[("targetAsset", "BNB")],
            "POST",
            "/sapi/v1/asset/dust-convert/query-convertible-assets",
        ),
        private(
            "wallet_dust_transfer",
            &[("asset", "USDT")],
            "POST",
            "/sapi/v1/asset/dust",
        ),
        private("wallet_dustlog", &[], "GET", "/sapi/v1/asset/dribblet"),
        private(
            "get_wallet_assets_that_can_be_converted_into_bnb",
            &[],
            "POST",
            "/sapi/v1/asset/dust-btc",
        ),
        public(
            "get_wallet_open_symbol_list",
            &[],
            "GET",
            "/sapi/v1/spot/open-symbol-list",
        ),
        public(
            "get_wallet_spot_asset_tags",
            &[],
            "GET",
            "/sapi/v1/spot/asset/tags",
        ),
        private(
            "toggle_wallet_bnb_burn_on_spot_trade_and_margin_interest",
            &[("spotBNBBurn", "true")],
            "POST",
            "/sapi/v1/bnbBurn",
        ),
        private(
            "wallet_fetch_deposit_address_list_with_network",
            &[("coin", "BTC")],
            "GET",
            "/sapi/v1/capital/deposit/address/list",
        ),
        private(
            "wallet_one_click_arrival_deposit_apply",
            &[("depositId", "123")],
            "POST",
            "/sapi/v1/capital/deposit/credit-apply",
        ),
    ]);
}

#[test]
fn algorithm_and_pm_pro_endpoints_use_documented_routes() {
    assert_cases(&[
        private(
            "algo_cancel_algo_order_future_algo",
            &[("algoId", "123")],
            "DELETE",
            "/sapi/v1/algo/futures/order",
        ),
        private(
            "query_algo_current_algo_open_orders_future_algo",
            &[],
            "GET",
            "/sapi/v1/algo/futures/openOrders",
        ),
        private(
            "query_algo_historical_algo_orders_future_algo",
            &[],
            "GET",
            "/sapi/v1/algo/futures/historicalOrders",
        ),
        private(
            "query_algo_sub_orders_future_algo",
            &[("algoId", "1")],
            "GET",
            "/sapi/v1/algo/futures/subOrders",
        ),
        private(
            "algo_time_weighted_average_price_future_algo",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("quantity", "1.25"),
                ("duration", "300"),
            ],
            "POST",
            "/sapi/v1/algo/futures/newOrderTwap",
        ),
        private(
            "algo_volume_participation_future_algo",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("quantity", "1.25"),
                ("urgency", "LOW"),
            ],
            "POST",
            "/sapi/v1/algo/futures/newOrderVp",
        ),
        private(
            "algo_cancel_algo_order_spot_algo",
            &[("algoId", "123")],
            "DELETE",
            "/sapi/v1/algo/spot/order",
        ),
        private(
            "query_algo_current_algo_open_orders_spot_algo",
            &[],
            "GET",
            "/sapi/v1/algo/spot/openOrders",
        ),
        private(
            "query_algo_historical_algo_orders_spot_algo",
            &[],
            "GET",
            "/sapi/v1/algo/spot/historicalOrders",
        ),
        private(
            "query_algo_sub_orders_spot_algo",
            &[("algoId", "1")],
            "GET",
            "/sapi/v1/algo/spot/subOrders",
        ),
        private(
            "algo_time_weighted_average_price_spot_algo",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("quantity", "1.25"),
                ("duration", "300"),
            ],
            "POST",
            "/sapi/v1/algo/spot/newOrderTwap",
        ),
        private(
            "algo_volume_participation_spot_algo",
            &[
                ("symbol", "BTCUSDT"),
                ("side", "BUY"),
                ("quantity", "1.25"),
                ("urgency", "LOW"),
                ("vpTimeLimit", "3600"),
            ],
            "POST",
            "/sapi/v1/algo/spot/newOrderVp",
        ),
        private(
            "pm_pro_bnb_transfer",
            &[("amount", "1.25"), ("transferSide", "TO_UM")],
            "POST",
            "/sapi/v1/portfolio/bnb-transfer",
        ),
        private(
            "change_pm_pro_auto_repay_futures_status",
            &[("autoRepay", "true")],
            "POST",
            "/sapi/v1/portfolio/repay-futures-switch",
        ),
        private(
            "delete_pm_pro_margin_call_level",
            &[],
            "DELETE",
            "/sapi/v1/portfolio/margin-call-level",
        ),
        private(
            "pm_pro_fund_auto_collection",
            &[],
            "POST",
            "/sapi/v1/portfolio/auto-collection",
        ),
        private(
            "pm_pro_fund_collection_by_asset",
            &[("asset", "USDT")],
            "POST",
            "/sapi/v1/portfolio/asset-collection",
        ),
        private(
            "get_pm_pro_auto_repay_futures_status",
            &[],
            "GET",
            "/sapi/v1/portfolio/repay-futures-switch",
        ),
        private(
            "get_pm_pro_delta_mode_status",
            &[],
            "GET",
            "/sapi/v1/portfolio/delta-mode",
        ),
        private(
            "get_pm_pro_margin_call_level",
            &[],
            "GET",
            "/sapi/v1/portfolio/margin-call-level",
        ),
        private(
            "get_pm_pro_portfolio_margin_pro_account_balance",
            &[],
            "GET",
            "/sapi/v1/portfolio/balance",
        ),
        private(
            "get_pm_pro_portfolio_margin_pro_account_info",
            &[],
            "GET",
            "/sapi/v1/portfolio/account",
        ),
        private(
            "get_pm_pro_portfolio_margin_pro_span_account_info",
            &[],
            "GET",
            "/sapi/v2/portfolio/account",
        ),
        private(
            "pm_pro_portfolio_margin_pro_bankruptcy_loan_repay",
            &[],
            "POST",
            "/sapi/v1/portfolio/repay",
        ),
        private(
            "query_pm_pro_portfolio_margin_pro_bankruptcy_loan_amount",
            &[],
            "GET",
            "/sapi/v1/portfolio/pmLoan",
        ),
        private(
            "query_pm_pro_portfolio_margin_pro_bankruptcy_loan_repay_history",
            &[],
            "GET",
            "/sapi/v1/portfolio/pmloan-history",
        ),
        private(
            "query_pm_pro_portfolio_margin_pro_negative_balance_interest_history",
            &[],
            "GET",
            "/sapi/v1/portfolio/interest-history",
        ),
        private(
            "repay_pm_pro_futures_negative_balance",
            &[],
            "POST",
            "/sapi/v1/portfolio/repay-futures-negative-balance",
        ),
        private(
            "set_pm_pro_margin_call_level",
            &[("marginCallLevel", "1.25")],
            "POST",
            "/sapi/v1/portfolio/margin-call-level",
        ),
        private(
            "pm_pro_switch_delta_mode",
            &[("deltaEnabled", "true")],
            "POST",
            "/sapi/v1/portfolio/delta-mode",
        ),
        private(
            "get_pm_pro_portfolio_margin_asset_leverage",
            &[],
            "GET",
            "/sapi/v1/portfolio/margin-asset-leverage",
        ),
        public(
            "pm_pro_portfolio_margin_collateral_rate",
            &[],
            "GET",
            "/sapi/v1/portfolio/collateralRate",
        ),
        public(
            "pm_pro_get_portfolio_margin_tiered_collateral_rates",
            &[],
            "GET",
            "/sapi/v2/portfolio/retail/collateralRate",
        ),
        private(
            "pm_pro_portfolio_margin_pro_tiered_collateral_rate",
            &[],
            "GET",
            "/sapi/v2/portfolio/collateralRate",
        ),
        public(
            "query_pm_pro_portfolio_margin_asset_index_price",
            &[],
            "GET",
            "/sapi/v1/portfolio/asset-index-price",
        ),
    ]);
}

#[test]
fn completion_account_endpoints_use_official_routes() {
    assert_cases(&[
        private(
            "tradfi_options_contract",
            &[],
            "POST",
            "/eapi/v1/stock/contract",
        ),
        private(
            "query_user_delegation_history",
            &[
                ("email", "sub@example.com"),
                ("startTime", "1700000000000"),
                ("endTime", "1700000010000"),
            ],
            "GET",
            "/sapi/v1/asset/custody/transfer-history",
        ),
        private(
            "fetch_withdraw_address_list",
            &[],
            "GET",
            "/sapi/v1/capital/withdraw/address/list",
        ),
        private(
            "fetch_withdraw_quota",
            &[],
            "GET",
            "/sapi/v1/capital/withdraw/quota",
        ),
        private(
            "cancel_withdrawal",
            &[("id", "b6ae22b3aa844210a7041aee7589627c")],
            "POST",
            "/sapi/v1/capital/withdraw/cancel",
        ),
        private(
            "get_withdrawal_history",
            &[],
            "GET",
            "/sapi/v1/capital/withdraw/history",
        ),
        private(
            "check_questionnaire_requirements",
            &[],
            "GET",
            "/sapi/v1/localentity/questionnaire-requirements",
        ),
        private(
            "get_travel_rule_deposit_history",
            &[],
            "GET",
            "/sapi/v1/localentity/deposit/history",
        ),
        private(
            "get_travel_rule_deposit_history_v2",
            &[],
            "GET",
            "/sapi/v2/localentity/deposit/history",
        ),
        private(
            "fetch_address_verification_list",
            &[],
            "GET",
            "/sapi/v1/addressVerify/list",
        ),
        private(
            "get_country_list",
            &[],
            "GET",
            "/sapi/v1/localentity/country/list",
        ),
        private(
            "get_region_list",
            &[("countryCode", "example")],
            "GET",
            "/sapi/v1/localentity/region/list",
        ),
        private(
            "submit_deposit_questionnaire_travel_rule",
            &[("tranId", "1"), ("questionnaire", "{}")],
            "PUT",
            "/sapi/v1/localentity/deposit/provide-info",
        ),
        private(
            "submit_deposit_questionnaire_v2",
            &[("depositId", "1"), ("questionnaire", "{}")],
            "PUT",
            "/sapi/v2/localentity/deposit/provide-info",
        ),
        private("vasp_list", &[], "GET", "/sapi/v1/localentity/vasp"),
        private(
            "get_travel_rule_withdrawal_history",
            &[],
            "GET",
            "/sapi/v1/localentity/withdraw/history",
        ),
        private(
            "get_travel_rule_withdrawal_history_v2",
            &[],
            "GET",
            "/sapi/v2/localentity/withdraw/history",
        ),
        private(
            "get_futures_lead_trader_status",
            &[],
            "GET",
            "/sapi/v1/copyTrading/futures/userStatus",
        ),
        private(
            "get_futures_lead_trading_symbol_whitelist",
            &[],
            "GET",
            "/sapi/v1/copyTrading/futures/leadSymbol",
        ),
        private(
            "get_dual_investment_product_list",
            &[
                ("optionType", "CALL"),
                ("exercisedCoin", "example"),
                ("investCoin", "example"),
            ],
            "GET",
            "/sapi/v1/dci/product/list",
        ),
        private(
            "check_dual_investment_accounts",
            &[],
            "GET",
            "/sapi/v1/dci/product/accounts",
        ),
        private(
            "get_dual_investment_positions",
            &[],
            "GET",
            "/sapi/v1/dci/product/positions",
        ),
        private(
            "subscribe_dual_investment_products",
            &[
                ("id", "example"),
                ("orderId", "example"),
                ("depositAmount", "1.25"),
            ],
            "POST",
            "/sapi/v1/dci/product/subscribe",
        ),
        private("get_bfusd_account", &[], "GET", "/sapi/v1/bfusd/account"),
        private(
            "get_bfusd_quota_details",
            &[],
            "GET",
            "/sapi/v1/bfusd/quota",
        ),
        private(
            "get_bfusd_rate_history",
            &[],
            "GET",
            "/sapi/v1/bfusd/history/rateHistory",
        ),
        private(
            "get_bfusd_redemption_history",
            &[],
            "GET",
            "/sapi/v1/bfusd/history/redemptionHistory",
        ),
        private(
            "get_bfusd_rewards_history",
            &[],
            "GET",
            "/sapi/v1/bfusd/history/rewardsHistory",
        ),
        private(
            "get_bfusd_subscription_history",
            &[],
            "GET",
            "/sapi/v1/bfusd/history/subscriptionHistory",
        ),
        private(
            "redeem_bfusd",
            &[("amount", "1.25"), ("type", "FAST")],
            "POST",
            "/sapi/v1/bfusd/redeem",
        ),
        private(
            "subscribe_bfusd",
            &[("asset", "USDT"), ("amount", "1.25")],
            "POST",
            "/sapi/v1/bfusd/subscribe",
        ),
        private(
            "get_collateral_record",
            &[],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/collateralRecord",
        ),
        private(
            "get_flexible_personal_left_quota",
            &[("productId", "example")],
            "GET",
            "/sapi/v1/simple-earn/flexible/personalLeftQuota",
        ),
        private(
            "get_flexible_subscription_preview",
            &[("productId", "example"), ("amount", "1.25")],
            "GET",
            "/sapi/v1/simple-earn/flexible/subscriptionPreview",
        ),
        private(
            "get_locked_personal_left_quota",
            &[("projectId", "example")],
            "GET",
            "/sapi/v1/simple-earn/locked/personalLeftQuota",
        ),
        private(
            "get_locked_subscription_preview",
            &[("projectId", "example"), ("amount", "1.25")],
            "GET",
            "/sapi/v1/simple-earn/locked/subscriptionPreview",
        ),
        private(
            "get_flexible_rate_history",
            &[("productId", "example")],
            "GET",
            "/sapi/v1/simple-earn/flexible/history/rateHistory",
        ),
        private(
            "set_flexible_auto_subscribe",
            &[("productId", "example"), ("autoSubscribe", "true")],
            "POST",
            "/sapi/v1/simple-earn/flexible/setAutoSubscribe",
        ),
        private(
            "set_locked_auto_subscribe",
            &[("positionId", "example"), ("autoSubscribe", "true")],
            "POST",
            "/sapi/v1/simple-earn/locked/setAutoSubscribe",
        ),
        private(
            "set_locked_product_redeem_option",
            &[("positionId", "example"), ("redeemTo", "SPOT")],
            "POST",
            "/sapi/v1/simple-earn/locked/setRedeemOption",
        ),
        private("get_rwusd_account", &[], "GET", "/sapi/v1/rwusd/account"),
        private(
            "get_rwusd_quota_details",
            &[],
            "GET",
            "/sapi/v1/rwusd/quota",
        ),
        private(
            "get_rwusd_rate_history",
            &[],
            "GET",
            "/sapi/v1/rwusd/history/rateHistory",
        ),
        private(
            "get_rwusd_redemption_history",
            &[],
            "GET",
            "/sapi/v1/rwusd/history/redemptionHistory",
        ),
        private(
            "get_rwusd_rewards_history",
            &[],
            "GET",
            "/sapi/v1/rwusd/history/rewardsHistory",
        ),
        private(
            "get_rwusd_subscription_history",
            &[],
            "GET",
            "/sapi/v1/rwusd/history/subscriptionHistory",
        ),
        private(
            "redeem_rwusd",
            &[("amount", "1.25"), ("type", "FAST")],
            "POST",
            "/sapi/v1/rwusd/redeem",
        ),
        private(
            "subscribe_rwusd",
            &[("asset", "USDT"), ("amount", "1.25")],
            "POST",
            "/sapi/v1/rwusd/subscribe",
        ),
        private(
            "get_yield_arena_activities",
            &[],
            "GET",
            "/sapi/v1/earn/arena/activities",
        ),
        private(
            "create_a_virtual_sub_account",
            &[("subAccountString", "example")],
            "POST",
            "/sapi/v1/sub-account/virtualSubAccount",
        ),
        private(
            "enable_futures_for_sub_account",
            &[("email", "sub@example.com")],
            "POST",
            "/sapi/v1/sub-account/futures/enable",
        ),
        private(
            "enable_options_for_sub_account",
            &[("email", "sub@example.com")],
            "POST",
            "/sapi/v1/sub-account/eoptions/enable",
        ),
        private(
            "add_ip_restriction_for_sub_account_api_key",
            &[
                ("email", "sub@example.com"),
                ("subAccountApiKey", "example"),
                ("status", "1"),
            ],
            "POST",
            "/sapi/v2/sub-account/subAccountApi/ipRestriction",
        ),
        private(
            "create_sub_account_api_key",
            &[
                ("email", "sub@example.com"),
                ("apiName", "example"),
                ("status", "1"),
            ],
            "POST",
            "/sapi/v1/sub-account/subAccountApi",
        ),
        private(
            "create_sub_account_api_key_v2",
            &[
                ("email", "sub@example.com"),
                ("apiName", "example"),
                ("status", "1"),
            ],
            "POST",
            "/sapi/v2/sub-account/subAccountApi",
        ),
        private(
            "delete_ip_list_for_a_sub_account_api_key",
            &[
                ("email", "sub@example.com"),
                ("subAccountApiKey", "example"),
                ("ipAddress", "example"),
            ],
            "DELETE",
            "/sapi/v1/sub-account/subAccountApi/ipRestriction/ipList",
        ),
        private(
            "delete_sub_account_api_key",
            &[
                ("email", "sub@example.com"),
                ("subAccountApiKey", "example"),
            ],
            "DELETE",
            "/sapi/v1/sub-account/subAccountApi",
        ),
        private(
            "get_ip_restriction_for_a_sub_account_api_key",
            &[
                ("email", "sub@example.com"),
                ("subAccountApiKey", "example"),
            ],
            "GET",
            "/sapi/v1/sub-account/subAccountApi/ipRestriction",
        ),
        private(
            "modify_sub_account_api_key_permission",
            &[
                ("email", "sub@example.com"),
                ("subAccountApiKey", "example"),
            ],
            "POST",
            "/sapi/v1/sub-account/subAccountApiPermission",
        ),
        private(
            "query_sub_account_api_key",
            &[("email", "sub@example.com")],
            "GET",
            "/sapi/v1/sub-account/subAccountApi",
        ),
        private(
            "get_move_position_history_for_sub_account",
            &[("symbol", "BTCUSDT"), ("page", "1"), ("rows", "1")],
            "GET",
            "/sapi/v1/sub-account/futures/move-position",
        ),
        private(
            "get_sub_account_deposit_address",
            &[("email", "sub@example.com"), ("coin", "BTC")],
            "GET",
            "/sapi/v1/capital/deposit/subAddress",
        ),
        private(
            "get_sub_account_deposit_history",
            &[("email", "sub@example.com")],
            "GET",
            "/sapi/v1/capital/deposit/subHisrec",
        ),
        private(
            "move_position_for_sub_account",
            &[
                ("fromUserEmail", "parent@example.com"),
                ("toUserEmail", "sub@example.com"),
                ("productType", "UM"),
                (
                    "orderArgs",
                    "[{\"symbol\":\"BTCUSDT\",\"quantity\":\"0.001\",\"positionSide\":\"BOTH\"}]",
                ),
            ],
            "POST",
            "/sapi/v1/sub-account/futures/move-position",
        ),
        private(
            "deposit_assets_into_the_managed_sub_account",
            &[
                ("toEmail", "example"),
                ("asset", "USDT"),
                ("amount", "1.25"),
            ],
            "POST",
            "/sapi/v1/managed-subaccount/deposit",
        ),
        private(
            "get_managed_sub_account_deposit_address",
            &[("email", "sub@example.com"), ("coin", "BTC")],
            "GET",
            "/sapi/v1/managed-subaccount/deposit/address",
        ),
        private(
            "query_managed_sub_account_asset_details",
            &[("email", "sub@example.com")],
            "GET",
            "/sapi/v1/managed-subaccount/asset",
        ),
        private(
            "query_managed_sub_account_futures_asset_details",
            &[("email", "sub@example.com")],
            "GET",
            "/sapi/v1/managed-subaccount/fetch-future-asset",
        ),
        private(
            "query_managed_sub_account_list",
            &[],
            "GET",
            "/sapi/v1/managed-subaccount/info",
        ),
        private(
            "query_managed_sub_account_margin_asset_details",
            &[("email", "sub@example.com")],
            "GET",
            "/sapi/v1/managed-subaccount/marginAsset",
        ),
        private(
            "query_managed_sub_account_snapshot",
            &[("email", "sub@example.com"), ("type", "SPOT")],
            "GET",
            "/sapi/v1/managed-subaccount/accountSnapshot",
        ),
        private(
            "query_managed_sub_account_transfer_log_master_account_investor",
            &[
                ("email", "sub@example.com"),
                ("startTime", "1700000000000"),
                ("endTime", "1700000010000"),
                ("page", "1"),
                ("limit", "1"),
            ],
            "GET",
            "/sapi/v1/managed-subaccount/queryTransLogForInvestor",
        ),
        private(
            "query_managed_sub_account_transfer_log_master_account_trading",
            &[
                ("email", "sub@example.com"),
                ("startTime", "1700000000000"),
                ("endTime", "1700000010000"),
                ("page", "1"),
                ("limit", "1"),
            ],
            "GET",
            "/sapi/v1/managed-subaccount/queryTransLogForTradeParent",
        ),
        private(
            "query_managed_sub_account_transfer_log_sub_account_trading",
            &[
                ("startTime", "1700000000000"),
                ("endTime", "1700000010000"),
                ("page", "1"),
                ("limit", "1"),
            ],
            "GET",
            "/sapi/v1/managed-subaccount/query-trans-log",
        ),
    ]);
}

#[test]
fn portfolio_earn_endpoints_use_official_routes() {
    assert_cases(&[
        private(
            "get_transferable_earn_asset_balance_for_portfolio_margin",
            &[("asset", "LDUSDT"), ("transferType", "EARN_TO_FUTURE")],
            "GET",
            "/sapi/v1/portfolio/earn-asset-balance",
        ),
        private(
            "transfer_ldusdt_rwusd_for_portfolio_margin",
            &[
                ("asset", "LDUSDT"),
                ("transferType", "EARN_TO_FUTURE"),
                ("amount", "1.25"),
            ],
            "POST",
            "/sapi/v1/portfolio/earn-asset-transfer",
        ),
    ]);
}

#[test]
fn enable_isolated_margin_account_route() {
    assert_cases(&[private(
        "enable_isolated_margin_account",
        &[("symbol", "BTCUSDT")],
        "POST",
        "/sapi/v1/margin/isolated/account",
    )]);
}

#[test]
fn disable_isolated_margin_account_route() {
    assert_cases(&[private(
        "disable_isolated_margin_account",
        &[("symbol", "BTCUSDT")],
        "DELETE",
        "/sapi/v1/margin/isolated/account",
    )]);
}

#[test]
fn concurrent_first_signed_requests_share_one_time_sync() {
    let (base_url, stop, handle) = multi_request_server();
    let client = BinanceClient::with_all_base_urls(
        Some("api-key".to_string()),
        Some("api-secret".to_string()),
        Duration::from_secs(10),
        base_url.clone(),
        base_url.clone(),
        base_url,
    )
    .expect("client");
    let results = block_on(async move {
        let calls = (0..6).map(|_| client.private_request("get_futures_account_info", Vec::new()));
        Ok(futures_util::future::join_all(calls).await)
    })
    .expect("runtime");
    stop.store(true, Ordering::SeqCst);
    let lines = handle.join().expect("server thread");
    for result in results {
        result.expect("request");
    }
    assert_eq!(
        lines.iter().filter(|line| is_time_sync(line)).count(),
        1,
        "{lines:?}"
    );
    assert_eq!(lines.len(), 7, "{lines:?}");
}

#[test]
fn server_time_uses_each_market_host_and_route() {
    assert_cases(&[
        public(
            "get_server_time",
            &[("market_type", "coin_futures")],
            "GET",
            "/dapi/v1/time",
        ),
        public(
            "get_server_time",
            &[("market_type", "options")],
            "GET",
            "/eapi/v1/time",
        ),
        public(
            "get_server_time",
            &[("market_type", "swap")],
            "GET",
            "/fapi/v1/time",
        ),
    ]);
}

// Institutional Loan REST API: https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/1.0.0/schema.yaml
#[test]
fn institutional_loan_routes_match_official_paths() {
    assert_cases(&[
        private(
            "edit_loan_group_member",
            &[
                ("groupId", "1"),
                ("subEmail", "abc@test.com"),
                ("enableSpot", "true"),
                ("enableMargin", "true"),
            ],
            "POST",
            "/sapi/v1/margin/loan-group/edit-member",
        ),
        private(
            "close_loan_group",
            &[("groupId", "1")],
            "DELETE",
            "/sapi/v1/margin/loan-group",
        ),
        private("get_loan_group", &[], "GET", "/sapi/v1/margin/loan-group"),
        private(
            "get_closed_loan_groups",
            &[],
            "GET",
            "/sapi/v1/margin/loan-groups/closed",
        ),
        private(
            "get_active_loan_groups",
            &[],
            "GET",
            "/sapi/v1/margin/loan-groups/activated",
        ),
        private(
            "get_loan_group_ltv_details",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/ltv-details",
        ),
        private(
            "borrow_loan_group",
            &[("groupId", "1"), ("assetName", "USDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/margin/loan-group/borrow",
        ),
        private(
            "get_loan_group_borrow_repay_records",
            &[("type", "BORROW")],
            "GET",
            "/sapi/v1/margin/loan-group/borrow-repay",
        ),
        private(
            "get_loan_group_interest_history",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/interest-history",
        ),
        private(
            "repay_loan_group",
            &[("groupId", "1"), ("assetName", "USDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/margin/loan-group/repay",
        ),
        private(
            "get_loan_group_interest_rebate_balance",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/interest-rebate-balance",
        ),
        private(
            "get_loan_group_interest_rebate_records",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/interest-rebate-balance/records",
        ),
        private(
            "get_loan_group_max_borrowable",
            &[("assetName", "USDT")],
            "GET",
            "/sapi/v1/margin/loan-group/max-borrowable",
        ),
        private(
            "get_loan_group_force_liquidation_records",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/force-liquidation",
        ),
        private(
            "get_loan_group_liquidation_transfer_records",
            &[],
            "GET",
            "/sapi/v1/margin/loan-group/liquidation-transfer-record",
        ),
        private(
            "transfer_out_loan_group",
            &[("asset", "USDT"), ("amount", "1000.5")],
            "POST",
            "/sapi/v1/margin/loan-group/transfer-out",
        ),
    ]);
}

#[test]
fn margin_listen_key_v2_keepalive_takes_no_listen_key() {
    // The margin SDK 9.0.0 (2026-12-02) deleted listenKey from PUT /sapi/v2/margin/listen-key;
    // the docs list only the API key header.
    assert_rejected_offline(&[(
        "keep_alive_margin_listen_key_v2",
        &[("listenKey", "listen-token")],
    )]);
}

#[test]
fn institutional_loan_documented_limits_are_checked_before_sending() {
    // Pages hold at most 100 records; a window over 100 days is an error, not a truncation.
    assert_rejected_offline(&[
        ("get_closed_loan_groups", &[("size", "101")]),
        (
            "get_loan_group_borrow_repay_records",
            &[("type", "TRANSFER")],
        ),
        (
            "get_loan_group_borrow_repay_records",
            &[
                ("type", "BORROW"),
                ("startTime", "0"),
                ("endTime", "8640000001"),
            ],
        ),
        (
            "get_loan_group_interest_history",
            &[("startTime", "0"), ("endTime", "8640000001")],
        ),
        (
            "get_loan_group_force_liquidation_records",
            &[("startTime", "0"), ("endTime", "8640000001")],
        ),
        (
            "get_loan_group_liquidation_transfer_records",
            &[("startTime", "0"), ("endTime", "8640000001")],
        ),
        ("get_loan_group_interest_rebate_records", &[("type", "3")]),
        (
            "repay_loan_group",
            &[
                ("groupId", "1"),
                ("assetName", "USDT"),
                ("amount", "1"),
                ("repayFrom", "FUTURES"),
            ],
        ),
    ]);
}

// Spot Block Matching REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/1.0.0/schema.yaml
#[test]
fn spot_block_matching_routes_match_official_paths() {
    assert_cases(&[
        private(
            "cancel_block_match_order",
            &[("orderId", "1")],
            "POST",
            "/sapi/v1/block-match/order/cancel",
        ),
        private(
            "extend_block_match_order",
            &[("orderId", "1")],
            "POST",
            "/sapi/v1/block-match/order/extend",
        ),
        private(
            "place_block_match_order",
            &[
                ("symbol", "BTC/USDT"),
                ("side", "BUY"),
                ("price", "100"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/block-match/order/place",
        ),
        private(
            "take_block_match_order",
            &[("settlementKey", "7fc713a30e1f4835ad5d3aaea150f32b")],
            "POST",
            "/sapi/v1/block-match/order/take",
        ),
        private(
            "get_open_block_match_orders",
            &[("page", "1"), ("rows", "1")],
            "GET",
            "/sapi/v1/block-match/order/query-open-order",
        ),
        private(
            "get_block_match_order_history",
            &[
                ("startTime", "1623319461670"),
                ("endTime", "1641782889000"),
                ("page", "1"),
                ("rows", "1"),
            ],
            "GET",
            "/sapi/v1/block-match/order/query-order-history",
        ),
        private(
            "get_block_match_symbols",
            &[],
            "POST",
            "/sapi/v1/block-match/symbols",
        ),
    ]);
}

#[test]
fn block_match_pairs_are_sent_as_written_even_with_a_product_table() {
    let table = crate::product_table::ProductTable::new(vec![crate::product_table::MarketInfo {
        exchange: "binance".to_string(),
        exchange_symbol: "BTCUSDT".to_string(),
        product_symbol: "BTC-USDT-SPOT".to_string(),
        product_type: "spot".to_string(),
        exchange_type: "spot".to_string(),
        base_currency: "BTC".to_string(),
        quote_currency: "USDT".to_string(),
        ..Default::default()
    }]);
    let request = run_case_with(
        &private(
            "place_block_match_order",
            &[
                ("symbol", "BTC/USDT"),
                ("side", "BUY"),
                ("price", "100"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/block-match/order/place",
        ),
        Some(table),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(request.contains("symbol=BTC%2FUSDT"), "{request}");
}

#[test]
fn spot_block_matching_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "place_block_match_order",
            &[
                ("symbol", "BTC/USDT"),
                ("side", "HOLD"),
                ("price", "100"),
                ("amount", "1"),
            ],
        ),
        (
            "get_open_block_match_orders",
            &[("page", "1"), ("rows", "2001")],
        ),
    ]);
}

// Discount Buy REST API: https://developers.binance.com/en/docs/catalog/investment-and-services-discount-buy/api/rest-api/1.0.0/schema.yaml
#[test]
fn discount_buy_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_discount_buy_products",
            &[("pageSize", "10"), ("pageIndex", "1")],
            "GET",
            "/sapi/v1/accumulator/product/list",
        ),
        private(
            "get_discount_buy_accounts",
            &[],
            "GET",
            "/sapi/v1/accumulator/product/sum-holding",
        ),
        private(
            "get_discount_buy_positions",
            &[("pageSize", "10"), ("pageIndex", "1")],
            "GET",
            "/sapi/v1/accumulator/product/position/list",
        ),
        private(
            "subscribe_discount_buy_products",
            &[("projectId", "1"), ("orderId", "1"), ("depositAmount", "1")],
            "POST",
            "/sapi/v1/accumulator/product/subscribe",
        ),
    ]);
}

#[test]
fn discount_buy_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "public get_discount_buy_products",
            &[("pageSize", "9"), ("pageIndex", "1")],
        ),
        (
            "public get_discount_buy_products",
            &[("pageSize", "101"), ("pageIndex", "1")],
        ),
        (
            "get_discount_buy_positions",
            &[("status", "OPEN"), ("pageSize", "10"), ("pageIndex", "1")],
        ),
    ]);
}

// Portfolio Account REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/1.0.0/schema.yaml
#[test]
fn portfolio_account_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_portfolio_account_basic_info",
            &[],
            "GET",
            "/sapi/v2/portfolio-account/trading-team/portfolio-basic-info",
        ),
        private(
            "get_portfolio_account_nav_history",
            &[("portfolioAccountId", "1000299351640")],
            "GET",
            "/sapi/v2/portfolio-account/trading-team/portfolio-nav-info",
        ),
        private(
            "get_portfolio_account_investor_history",
            &[
                ("portfolioAccountId", "1000299351640"),
                ("investorId", "821792"),
            ],
            "GET",
            "/sapi/v2/portfolio-account/trading-team/investor-portfolio-his-info",
        ),
        private(
            "get_portfolio_account_redemption_calendar",
            &[],
            "GET",
            "/sapi/v2/capital-connect/trading-team/redemption/calendar",
        ),
        private(
            "set_portfolio_account_api_sharing",
            &[("portfolioAccountId", "CC00556589"), ("enabled", "true")],
            "POST",
            "/sapi/v2/portfolio-account/trading-team/change-api-sharing-switch",
        ),
        private(
            "get_portfolio_account_api_sharing_status",
            &[("portfolioAccountId", "CC00556589")],
            "GET",
            "/sapi/v2/portfolio-account/trading-team/api-sharing-status",
        ),
        private(
            "get_portfolio_account_investor_nav_history",
            &[("portfolioId", "CC00556589")],
            "GET",
            "/sapi/v1/portfolio-account/investor/portfolio-nav-info",
        ),
        private(
            "get_portfolio_account_investor_records",
            &[("portfolioId", "CC00556589")],
            "GET",
            "/sapi/v1/portfolio-account/investor/portfolio-history-info",
        ),
        private(
            "get_portfolio_account_investor_asset_value",
            &[("portfolioId", "CC00556589")],
            "GET",
            "/sapi/v1/portfolio-account/investor/portfolio-realtime-asset-value",
        ),
    ]);
}

// Fully Paid Securities Lending REST API: https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/1.0.0/schema.yaml
#[test]
fn fpsl_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_fpsl_disclaimer",
            &[],
            "GET",
            "/sapi/v1/equity/fpsl/disclaimer",
        ),
        private(
            "enroll_fpsl",
            &[("q1BalanceDeclared", "true")],
            "POST",
            "/sapi/v1/equity/fpsl/enroll",
        ),
        private("get_fpsl_status", &[], "GET", "/sapi/v1/equity/fpsl/status"),
        private(
            "close_fpsl",
            &[],
            "POST",
            "/sapi/v1/equity/fpsl/switch/close",
        ),
        private(
            "reopen_fpsl",
            &[],
            "POST",
            "/sapi/v1/equity/fpsl/switch/open",
        ),
        private(
            "get_fpsl_overview",
            &[],
            "GET",
            "/sapi/v1/equity/fpsl/overview",
        ),
        private(
            "get_fpsl_on_loan",
            &[("startDate", "2026-10-01"), ("endDate", "2026-10-20")],
            "GET",
            "/sapi/v1/equity/fpsl/on-loan",
        ),
        private(
            "get_fpsl_symbol_history",
            &[("assetCode", "EQ_AAPL")],
            "GET",
            "/sapi/v1/equity/fpsl/symbol/history",
        ),
    ]);
}

#[test]
fn fpsl_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        ("enroll_fpsl", &[]),
        (
            "get_fpsl_symbol_history",
            &[(
                "assetCode",
                "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
            )],
        ),
        (
            "get_fpsl_symbol_history",
            &[("assetCode", "EQ_AAPL"), ("size", "101")],
        ),
    ]);
}

// VIP Service REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/1.0.0/schema.yaml
#[test]
fn vip_service_routes_match_official_paths() {
    assert_cases(&[
        private(
            "add_vip_futures_ip_whitelists",
            &[("endpoint", "FAPI-MM"), ("ipAddresses", "192.168.1.1")],
            "POST",
            "/sapi/v1/vip/vip-portal/futures/ip-whitelists",
        ),
        private(
            "get_vip_futures_ip_whitelists",
            &[],
            "GET",
            "/sapi/v1/vip/vip-portal/futures/ip-whitelists",
        ),
        private(
            "remove_vip_futures_ip_whitelists",
            &[("endpoint", "FAPI-MM"), ("ipAddresses", "192.168.1.1")],
            "DELETE",
            "/sapi/v1/vip/vip-portal/futures/ip-whitelists",
        ),
        private(
            "get_compliance_notice_detail",
            &[("type", "offboard")],
            "GET",
            "/sapi/v1/compliance/notice/detail",
        ),
        private(
            "get_vip_futures_ip_rate_limits",
            &[("productType", "CM")],
            "GET",
            "/sapi/v1/vip/vip-portal/futures/rate-limits/ips",
        ),
        private(
            "get_vip_futures_ip_rate_limits_page",
            &[("productType", "CM"), ("pageIndex", "1"), ("pageSize", "1")],
            "GET",
            "/sapi/v1/vip/vip-portal/futures/rate-limits/ips/pages",
        ),
        private(
            "get_vip_futures_order_rate_limits",
            &[("productType", "CM")],
            "GET",
            "/sapi/v1/vip/vip-portal/futures/rate-limits/orders",
        ),
        private(
            "get_vip_futures_order_rate_limits_page",
            &[("productType", "CM"), ("pageIndex", "1"), ("pageSize", "1")],
            "GET",
            "/sapi/v1/vip/vip-portal/futures/rate-limits/orders/pages",
        ),
        private(
            "get_vip_liquidity_program_overview",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/overview",
        ),
        private(
            "get_vip_liquidity_program_performance",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/performance",
        ),
        private(
            "get_vip_liquidity_program_weekly_result",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/weekly-result",
        ),
        private(
            "get_vip_symbol_commission_fee",
            &[("product_symbol", "BTC-USDT-SPOT")],
            "GET",
            "/sapi/v1/commission/queryCommissionFee",
        ),
    ]);
}

#[test]
fn vip_service_ip_addresses_repeat_on_the_wire() {
    for (name, method) in [
        ("add_vip_futures_ip_whitelists", "POST"),
        ("remove_vip_futures_ip_whitelists", "DELETE"),
    ] {
        let request = capture(&private(
            name,
            &[
                ("endpoint", "FAPI-MM"),
                ("ipAddresses", "192.168.1.1"),
                ("ipAddresses", "192.168.1.2"),
            ],
            method,
            "/sapi/v1/vip/vip-portal/futures/ip-whitelists",
        ));
        assert!(
            request.contains("ipAddresses=192.168.1.1&ipAddresses=192.168.1.2"),
            "{name}: {request}"
        );
    }
}

#[test]
fn vip_service_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "add_vip_futures_ip_whitelists",
            &[("endpoint", "SPOT-MM"), ("ipAddresses", "192.168.1.1")],
        ),
        ("get_vip_futures_ip_rate_limits", &[("productType", "XM")]),
        (
            "get_vip_futures_ip_rate_limits_page",
            &[
                ("productType", "UM"),
                ("pageIndex", "0"),
                ("pageSize", "10"),
            ],
        ),
        (
            "get_vip_futures_order_rate_limits_page",
            &[
                ("productType", "UM"),
                ("pageIndex", "1"),
                ("pageSize", "101"),
            ],
        ),
    ]);
}

// OMS Toolkit REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/1.0.0/schema.yaml
#[test]
fn oms_toolkit_routes_match_official_paths() {
    assert_cases(&[
        private(
            "set_spot_api_referral_user_customization",
            &[("customerId", "1"), ("apiAgentCode", "1")],
            "POST",
            "/sapi/v1/apiReferral/userCustomization",
        ),
        private(
            "get_spot_api_referral_user_customization",
            &[("apiAgentCode", "brokerId")],
            "GET",
            "/sapi/v1/apiReferral/userCustomization",
        ),
        private(
            "set_spot_api_referral_customization",
            &[("customerId", "1"), ("email", "test12345@126.com")],
            "POST",
            "/sapi/v1/apiReferral/customization",
        ),
        private(
            "get_spot_api_referral_customization",
            &[],
            "GET",
            "/sapi/v1/apiReferral/customization",
        ),
        private(
            "get_spot_api_referral_new_user_status",
            &[("apiAgentCode", "brokerId")],
            "GET",
            "/sapi/v1/apiReferral/ifNewUser",
        ),
        private(
            "get_spot_api_referral_kickback_records",
            &[],
            "GET",
            "/sapi/v1/apiReferral/kickback/recentRecord",
        ),
        private(
            "get_spot_api_referral_rebate_records",
            &[
                ("startTime", "1700000000000"),
                ("endTime", "1700086400000"),
                ("limit", "100"),
            ],
            "GET",
            "/sapi/v1/apiReferral/rebate/recentRecord",
        ),
        private(
            "set_pm_api_referral_user_customization",
            &[("customerId", "1"), ("brokerId", "1")],
            "POST",
            "/papi/v1/apiReferral/userCustomization",
        ),
        private(
            "get_pm_api_referral_user_customization",
            &[("brokerId", "1")],
            "GET",
            "/papi/v1/apiReferral/userCustomization",
        ),
        private(
            "set_futures_api_referral_user_customization",
            &[("customerId", "1"), ("brokerId", "1")],
            "POST",
            "/fapi/v1/apiReferral/userCustomization",
        ),
        private(
            "get_futures_api_referral_user_customization",
            &[("brokerId", "1")],
            "GET",
            "/fapi/v1/apiReferral/userCustomization",
        ),
        private(
            "set_futures_api_referral_customization",
            &[("customerId", "1"), ("email", "test12345@126.com")],
            "POST",
            "/fapi/v1/apiReferral/customization",
        ),
        private(
            "get_futures_api_referral_customization",
            &[],
            "GET",
            "/fapi/v1/apiReferral/customization",
        ),
        private(
            "get_futures_api_referral_overview",
            &[],
            "GET",
            "/fapi/v1/apiReferral/overview",
        ),
        private(
            "get_futures_api_referral_rebate_volume",
            &[],
            "GET",
            "/fapi/v1/apiReferral/rebateVol",
        ),
        private(
            "get_futures_api_referral_trader_summary",
            &[],
            "GET",
            "/fapi/v1/apiReferral/traderSummary",
        ),
        private(
            "get_futures_api_referral_trader_number",
            &[],
            "GET",
            "/fapi/v1/apiReferral/traderNum",
        ),
        private(
            "get_futures_api_referral_trade_volume",
            &[],
            "GET",
            "/fapi/v1/apiReferral/tradeVol",
        ),
        private(
            "get_pm_api_referral_new_user_status",
            &[("brokerId", "1")],
            "GET",
            "/papi/v1/apiReferral/ifNewUser",
        ),
        private(
            "get_futures_api_referral_new_user_status",
            &[("brokerId", "1")],
            "GET",
            "/fapi/v1/apiReferral/ifNewUser",
        ),
    ]);
}

#[test]
fn oms_toolkit_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        ("get_futures_api_referral_overview", &[("type", "3")]),
        (
            "get_pm_api_referral_new_user_status",
            &[("brokerId", "1"), ("type", "0")],
        ),
        (
            "get_spot_api_referral_customization",
            &[("customerId", "1"), ("email", "test12345@126.com")],
        ),
        (
            "get_futures_api_referral_customization",
            &[("customerId", "1"), ("email", "test12345@126.com")],
        ),
        (
            "get_spot_api_referral_rebate_records",
            &[
                ("startTime", "1700000000000"),
                ("endTime", "1700604800001"),
                ("limit", "100"),
            ],
        ),
        (
            "get_spot_api_referral_rebate_records",
            &[
                ("startTime", "1700000000000"),
                ("endTime", "1700000001000"),
                ("limit", "501"),
            ],
        ),
    ]);
}

// CAAS REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/1.0.0/schema.yaml
#[test]
fn caas_routes_match_official_paths() {
    assert_cases(&[
        private(
            "change_broker_sub_account_api_permission",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
                ),
                ("canTrade", "true"),
                ("marginTrade", "true"),
                ("futuresTrade", "true"),
            ],
            "POST",
            "/sapi/v1/broker/subAccountApi/permission",
        ),
        private(
            "create_broker_sub_account",
            &[],
            "POST",
            "/sapi/v1/broker/subAccount",
        ),
        private(
            "delete_broker_sub_account",
            &[("subAccountId", "1")],
            "DELETE",
            "/sapi/v1/broker/subAccount",
        ),
        private(
            "get_broker_sub_accounts",
            &[],
            "GET",
            "/sapi/v1/broker/subAccount",
        ),
        private(
            "create_broker_sub_account_api_key",
            &[("subAccountId", "1"), ("canTrade", "true")],
            "POST",
            "/sapi/v1/broker/subAccountApi",
        ),
        private(
            "delete_broker_sub_account_api_key",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
                ),
            ],
            "DELETE",
            "/sapi/v1/broker/subAccountApi",
        ),
        private(
            "get_broker_sub_account_api_keys",
            &[("subAccountId", "1")],
            "GET",
            "/sapi/v1/broker/subAccountApi",
        ),
        private(
            "delete_broker_sub_account_api_ip_restriction",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
                ),
            ],
            "DELETE",
            "/sapi/v1/broker/subAccountApi/ipRestriction/ipList",
        ),
        private(
            "enable_broker_sub_account_futures",
            &[("subAccountId", "1"), ("futures", "true")],
            "POST",
            "/sapi/v1/broker/subAccount/futures",
        ),
        private(
            "set_broker_sub_account_margin_interest_bnb_burn",
            &[("subAccountId", "1"), ("interestBNBBurn", "true")],
            "POST",
            "/sapi/v1/broker/subAccount/bnbBurn/marginInterest",
        ),
        private(
            "set_broker_sub_account_spot_bnb_burn",
            &[("subAccountId", "1"), ("spotBNBBurn", "true")],
            "POST",
            "/sapi/v1/broker/subAccount/bnbBurn/spot",
        ),
        private(
            "set_broker_sub_account_api_universal_transfer_permission",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
                ),
                ("canUniversalTransfer", "true"),
            ],
            "POST",
            "/sapi/v1/broker/subAccountApi/permission/universalTransfer",
        ),
        private(
            "get_broker_sub_account_bnb_burn_status",
            &[("subAccountId", "1")],
            "GET",
            "/sapi/v1/broker/subAccount/bnbBurn/status",
        ),
        private(
            "get_broker_sub_account_api_ip_restriction",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "vmPUZE6mv9SD5VNHk4HlWFsOr6aKE2zvsw0MuIgwCIPy6utIco14y7Ju91duEh8A",
                ),
            ],
            "GET",
            "/sapi/v1/broker/subAccountApi/ipRestriction",
        ),
        private(
            "get_broker_account_info",
            &[],
            "GET",
            "/sapi/v1/broker/info",
        ),
        private(
            "update_broker_sub_account_api_ip_restriction",
            &[
                ("subAccountId", "1"),
                (
                    "subAccountApiKey",
                    "k5V49ldtn4tszj6W3hystegdfvmGbqDzjmkCtpTvC0G74WhK7yd4rfCTo4lShf",
                ),
                ("status", "1"),
            ],
            "POST",
            "/sapi/v2/broker/subAccountApi/ipRestriction",
        ),
        private(
            "create_broker_futures_account_transfer",
            &[
                ("subAccountId", "1"),
                ("asset", "USDT"),
                ("amount", "1"),
                ("type", "1"),
            ],
            "POST",
            "/sapi/v1/broker/futures/accountTransfer",
        ),
        private(
            "get_broker_sub_account_deposit_history",
            &[],
            "GET",
            "/sapi/v1/broker/subAccount/depositHist",
        ),
        private(
            "get_broker_sub_account_deposit_history_v2",
            &[("depositId", "1"), ("subAccountId", "1")],
            "GET",
            "/sapi/v2/broker/subAccount/depositHist",
        ),
        private(
            "get_broker_sub_account_futures_summary",
            &[("futuresType", "1")],
            "GET",
            "/sapi/v3/broker/subAccount/futuresSummary",
        ),
        private(
            "get_broker_sub_account_margin_summary",
            &[("subAccountId", "1")],
            "GET",
            "/sapi/v1/broker/subAccount/marginSummary",
        ),
        private(
            "get_broker_sub_account_spot_summary",
            &[("subAccountId", "1")],
            "GET",
            "/sapi/v1/broker/subAccount/spotSummary",
        ),
        private(
            "get_broker_futures_transfer_history",
            &[("subAccountId", "1"), ("futuresType", "1")],
            "GET",
            "/sapi/v1/broker/transfer/futures",
        ),
        private(
            "create_broker_futures_transfer",
            &[("futuresType", "1"), ("asset", "BTCUSDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/broker/transfer/futures",
        ),
        private(
            "get_broker_transfer_history",
            &[("fromId", "1")],
            "GET",
            "/sapi/v1/broker/transfer",
        ),
        private(
            "create_broker_transfer",
            &[("asset", "BTCUSDT"), ("amount", "1")],
            "POST",
            "/sapi/v1/broker/transfer",
        ),
        private(
            "get_broker_universal_transfer_history",
            &[("fromId", "1")],
            "GET",
            "/sapi/v1/broker/universalTransfer",
        ),
        private(
            "create_broker_universal_transfer",
            &[
                ("fromAccountType", "SPOT"),
                ("toAccountType", "SPOT"),
                ("asset", "BTCUSDT"),
                ("amount", "1"),
            ],
            "POST",
            "/sapi/v1/broker/universalTransfer",
        ),
        private(
            "set_broker_coin_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("pair", "BTCUSD"),
                ("makerAdjustment", "100"),
                ("takerAdjustment", "100"),
            ],
            "POST",
            "/sapi/v1/broker/subAccountApi/commission/coinFutures",
        ),
        private(
            "get_broker_coin_futures_commission_adjustment",
            &[("subAccountId", "1"), ("pair", "BTCUSD")],
            "GET",
            "/sapi/v1/broker/subAccountApi/commission/coinFutures",
        ),
        private(
            "set_broker_sub_account_commission",
            &[
                ("subAccountId", "1"),
                ("makerCommission", "0.001"),
                ("takerCommission", "0.002"),
            ],
            "POST",
            "/sapi/v1/broker/subAccountApi/commission",
        ),
        private(
            "set_broker_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("product_symbol", "BTC-USDT-SWAP"),
                ("makerAdjustment", "100"),
                ("takerAdjustment", "100"),
            ],
            "POST",
            "/sapi/v1/broker/subAccountApi/commission/futures",
        ),
        private(
            "get_broker_futures_commission_adjustment",
            &[("subAccountId", "1"), ("product_symbol", "BTC-USDT-SWAP")],
            "GET",
            "/sapi/v1/broker/subAccountApi/commission/futures",
        ),
        private(
            "get_broker_spot_rebate_records",
            &[],
            "GET",
            "/sapi/v1/broker/rebate/recentRecord",
        ),
        private(
            "get_broker_futures_rebate_records",
            &[
                ("futuresType", "1"),
                ("startTime", "1623319461670"),
                ("endTime", "1641782889000"),
            ],
            "GET",
            "/sapi/v1/broker/rebate/futures/recentRecord",
        ),
    ]);
}

#[test]
fn caas_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "create_broker_sub_account",
            &[("tag", "TTTTTTTTTTTTTTTTTTTTTTTTTTTTTTTT")],
        ),
        ("get_broker_sub_accounts", &[("size", "501")]),
        (
            "enable_broker_sub_account_futures",
            &[("subAccountId", "1"), ("futures", "false")],
        ),
        (
            "update_broker_sub_account_api_ip_restriction",
            &[
                ("subAccountId", "1"),
                ("subAccountApiKey", "key"),
                ("status", "3"),
            ],
        ),
        (
            "create_broker_futures_account_transfer",
            &[
                ("subAccountId", "1"),
                ("asset", "USDT"),
                ("amount", "1"),
                ("type", "5"),
            ],
        ),
        ("get_broker_sub_account_deposit_history", &[("status", "2")]),
        (
            "get_broker_sub_account_deposit_history",
            &[("startTime", "1700000000000"), ("endTime", "1700604800000")],
        ),
        (
            "get_broker_sub_account_futures_summary",
            &[("futuresType", "3")],
        ),
        (
            "get_broker_sub_account_futures_summary",
            &[("futuresType", "1"), ("size", "21")],
        ),
        ("get_broker_sub_account_margin_summary", &[]),
        ("get_broker_sub_account_spot_summary", &[("page", "1")]),
        ("get_broker_sub_account_spot_summary", &[("size", "21")]),
        ("get_broker_transfer_history", &[]),
        ("get_broker_universal_transfer_history", &[("page", "1")]),
        (
            "create_broker_transfer",
            &[
                ("asset", "USDT"),
                ("amount", "1"),
                ("clientTranId", "CCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCCC"),
            ],
        ),
        (
            "set_broker_coin_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("pair", "BTCUSD"),
                ("makerAdjustment", "101"),
                ("takerAdjustment", "100"),
            ],
        ),
        (
            "set_broker_coin_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("pair", "BTCUSD"),
                ("makerAdjustment", "100"),
                ("takerAdjustment", "501"),
            ],
        ),
        (
            "set_broker_sub_account_commission",
            &[
                ("subAccountId", "1"),
                ("makerCommission", "0.0009"),
                ("takerCommission", "0.002"),
            ],
        ),
        (
            "set_broker_sub_account_commission",
            &[
                ("subAccountId", "1"),
                ("makerCommission", "0.001"),
                ("takerCommission", "0.002"),
                ("marginTakerCommission", "0.00201"),
            ],
        ),
        (
            "set_broker_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("symbol", "BTCUSDT"),
                ("makerAdjustment", "201"),
                ("takerAdjustment", "100"),
            ],
        ),
        (
            "set_broker_futures_commission_adjustment",
            &[
                ("subAccountId", "1"),
                ("symbol", "BTCUSDT"),
                ("makerAdjustment", "100"),
                ("takerAdjustment", "401"),
            ],
        ),
        (
            "get_broker_spot_rebate_records",
            &[("startTime", "1700000000000"), ("endTime", "1700604800000")],
        ),
        (
            "get_broker_futures_rebate_records",
            &[
                ("futuresType", "1"),
                ("startTime", "1700000000000"),
                ("endTime", "1700000001000"),
                ("size", "101"),
            ],
        ),
    ]);
}

// HK Stocks Trading REST API: https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/1.0.0/schema.yaml
#[test]
fn hk_stocks_trading_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_hk_equity_exchange_info",
            &[],
            "GET",
            "/sapi/v1/equity-hk/market/exchangeInfo",
        ),
        public(
            "get_hk_equity_tokenized_assets",
            &[],
            "GET",
            "/sapi/v1/equity-hk/market/tokenized-assets",
        ),
        public(
            "get_hk_equity_quote",
            &[("symbol", "00700")],
            "GET",
            "/sapi/v1/equity-hk/market/quote",
        ),
        private(
            "get_hk_equity_fx_rates",
            &[],
            "GET",
            "/sapi/v1/equity-hk/fx/rate",
        ),
        public(
            "get_hk_equity_depth",
            &[("symbol", "00700")],
            "GET",
            "/sapi/v1/equity-hk/market/depth",
        ),
        private(
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("price", "320.40"),
                ("quantity", "100"),
            ],
            "POST",
            "/sapi/v1/equity-hk/order/place",
        ),
        private(
            "preview_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("price", "320.40"),
                ("quantity", "100"),
            ],
            "GET",
            "/sapi/v1/equity-hk/order/preview",
        ),
        private(
            "get_hk_equity_max_buy_quantity",
            &[
                ("symbol", "00700"),
                ("orderType", "LIMIT"),
                ("price", "320.40"),
                ("balance", "0"),
            ],
            "GET",
            "/sapi/v1/equity-hk/order/max-quantity",
        ),
        private(
            "cancel_hk_equity_order",
            &[("orderId", "a1b2c3d4-5678-90ab-cdef-1234567890ab")],
            "POST",
            "/sapi/v1/equity-hk/order/cancel",
        ),
        private(
            "cancel_all_hk_equity_orders",
            &[],
            "POST",
            "/sapi/v1/equity-hk/order/cancel-all",
        ),
        private(
            "get_open_hk_equity_orders",
            &[],
            "GET",
            "/sapi/v1/equity-hk/order/open-orders",
        ),
        private(
            "get_hk_equity_order_history",
            &[("startTime", "1789000000000"), ("endTime", "1790000000000")],
            "GET",
            "/sapi/v1/equity-hk/order/history",
        ),
        private(
            "get_hk_equity_order_detail",
            &[("orderId", "a1b2c3d4-5678-90ab-cdef-1234567890ab")],
            "GET",
            "/sapi/v1/equity-hk/order/detail",
        ),
        private(
            "get_hk_equity_trade_history",
            &[("startTime", "1789000000000"), ("endTime", "1790000000000")],
            "GET",
            "/sapi/v1/equity-hk/trade/history",
        ),
        private(
            "mint_hk_equity_token",
            &[
                ("underlyingAsset", "03968"),
                ("underlyingAssetAmount", "100"),
            ],
            "POST",
            "/sapi/v1/equity-hk/tokenized/mint",
        ),
        private(
            "redeem_hk_equity_token",
            &[
                ("tokenizedAsset", "03968B"),
                ("tokenizedAssetAmount", "100"),
            ],
            "POST",
            "/sapi/v1/equity-hk/tokenized/redeem",
        ),
        private(
            "get_hk_equity_convert_status",
            &[
                ("clientOrderId", "mint_2c9c92b74f1e4a7c8f3b9e1a2d3c4b5a"),
                ("convertType", "MINT"),
            ],
            "GET",
            "/sapi/v1/equity-hk/tokenized/convert-status",
        ),
        private(
            "get_hk_equity_convert_history",
            &[],
            "GET",
            "/sapi/v1/equity-hk/tokenized/history",
        ),
        private(
            "sign_hk_equity_disclaimer",
            &[],
            "POST",
            "/sapi/v1/equity-hk/account/disclaimer",
        ),
        private(
            "create_or_renew_hk_equity_listen_key",
            &[],
            "POST",
            "/sapi/v1/equity-hk/listenKey",
        ),
        private(
            "create_hk_equity_market_stream_token",
            &[],
            "POST",
            "/sapi/v1/equity-hk/wss-token",
        ),
    ]);
}

#[test]
fn hk_stock_timed_routes_send_the_key_and_timestamp_without_a_signature() {
    for (name, method, path) in [
        (
            "get_hk_equity_fx_rates",
            "GET",
            "/sapi/v1/equity-hk/fx/rate",
        ),
        (
            "create_or_renew_hk_equity_listen_key",
            "POST",
            "/sapi/v1/equity-hk/listenKey",
        ),
        (
            "create_hk_equity_market_stream_token",
            "POST",
            "/sapi/v1/equity-hk/wss-token",
        ),
    ] {
        let request = capture(&private(name, &[], method, path));
        assert!(request.contains("timestamp="), "{request}");
        assert!(request.contains("recvWindow=5000"), "{request}");
        assert!(!request.contains("signature="), "{request}");
        assert!(
            request
                .to_ascii_lowercase()
                .contains("x-mbx-apikey: api-key"),
            "{request}"
        );
    }
}

#[test]
fn hk_stock_tickers_are_sent_as_written() {
    let request = capture(&public(
        "get_hk_equity_quote",
        &[("symbol", "00700,03968")],
        "GET",
        "/sapi/v1/equity-hk/market/quote",
    ));
    assert!(request.contains("symbol=00700%2C03968"), "{request}");
}

#[test]
fn hk_stocks_documented_rules_are_checked_before_sending() {
    let tickers: &'static str = vec!["00700"; 101].join(",").leak();
    let quote: &'static [(&str, &str)] = vec![("symbol", tickers)].leak();
    assert_rejected_offline(&[
        ("public get_hk_equity_quote", quote),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "MARKET"),
                ("quantity", "100"),
                ("price", "320.40"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "MARKET"),
                ("quantity", "100"),
                ("timeInForce", "GTC"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
                ("stopPrice", "320.00"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "STOP_LOSS_LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "STOP_LOSS_LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
                ("stopPrice", "320.00"),
                ("tradingSession", "HK_CTS"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "STOP_LOSS_LIMIT"),
                ("quantity", "100"),
                ("price", "319.80"),
                ("stopPrice", "320.00"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "SELL"),
                ("orderType", "TAKE_PROFIT_LIMIT"),
                ("quantity", "100"),
                ("price", "320.20"),
                ("stopPrice", "320.00"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100"),
                ("price", "320.405"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100.5"),
                ("price", "320.40"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
                ("clientOrderId", "abcdefghij0123456789x"),
            ],
        ),
        (
            "place_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "BUY"),
                ("orderType", "LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
                ("clientOrderId", "order.1"),
            ],
        ),
        (
            "preview_hk_equity_order",
            &[
                ("symbol", "00700"),
                ("side", "SELL"),
                ("orderType", "TAKE_PROFIT_LIMIT"),
                ("quantity", "100"),
                ("price", "320.40"),
            ],
        ),
        (
            "get_hk_equity_max_buy_quantity",
            &[
                ("symbol", "00700"),
                ("orderType", "LIMIT"),
                ("price", "320.405"),
                ("balance", "10000.00"),
            ],
        ),
        ("get_hk_equity_order_detail", &[]),
        (
            "mint_hk_equity_token",
            &[
                ("underlyingAsset", "03968"),
                ("underlyingAssetAmount", "1.5"),
            ],
        ),
        (
            "redeem_hk_equity_token",
            &[
                ("tokenizedAsset", "03968B"),
                ("tokenizedAssetAmount", "1.5"),
            ],
        ),
        ("get_hk_equity_convert_status", &[("convertType", "MINT")]),
        (
            "get_hk_equity_convert_status",
            &[
                ("convertType", "MINT"),
                ("clientOrderId", "mint_2c9c92b74f1e4a7c8f3b9e1a2d3c4b5a"),
                ("tranId", "1230000000001"),
            ],
        ),
        (
            "get_hk_equity_order_history",
            &[
                ("startTime", "1789000000000"),
                ("endTime", "1790000000000"),
                ("size", "101"),
            ],
        ),
        ("get_hk_equity_convert_history", &[("limit", "101")]),
    ]);
}

// Stock Option Trading REST API: https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/1.0.0/schema.yaml
#[test]
fn stock_option_trading_routes_match_official_paths() {
    assert_cases(&[
        public(
            "get_equity_option_expirations",
            &[("underlyingSymbol", "NVDA")],
            "GET",
            "/sapi/v1/equity/option/market/expirations",
        ),
        public(
            "get_equity_option_contracts",
            &[
                ("underlyingSymbol", "NVDA"),
                ("expirationDate", "2026-09-30"),
            ],
            "GET",
            "/sapi/v1/equity/option/market/contracts",
        ),
        public(
            "get_equity_option_exchange_info",
            &[("symbol", "NVDA260930C00100000")],
            "GET",
            "/sapi/v1/equity/option/market/exchangeInfo",
        ),
        private(
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "1.5"),
            ],
            "POST",
            "/sapi/v1/equity/option/order/place",
        ),
        private(
            "cancel_equity_option_order",
            &[("orderId", "c3c58f49-7b0d-4b9e-a2db-1a2f9a3b8c71")],
            "POST",
            "/sapi/v1/equity/option/order/cancel",
        ),
        private(
            "cancel_all_equity_option_orders",
            &[],
            "POST",
            "/sapi/v1/equity/option/order/cancel-all",
        ),
        private(
            "exercise_equity_option",
            &[("symbol", "NVDA260930C00100000"), ("quantity", "1")],
            "POST",
            "/sapi/v1/equity/option/exercise/submit",
        ),
        private(
            "get_open_equity_option_orders",
            &[],
            "GET",
            "/sapi/v1/equity/option/order/open-orders",
        ),
        private(
            "get_equity_option_order_history",
            &[("startTime", "1790100000000"), ("endTime", "1790200000000")],
            "GET",
            "/sapi/v1/equity/option/order/history",
        ),
        private(
            "get_equity_option_order_detail",
            &[("orderId", "c3c58f49-7b0d-4b9e-a2db-1a2f9a3b8c71")],
            "GET",
            "/sapi/v1/equity/option/order/detail",
        ),
        private(
            "get_equity_option_trade_history",
            &[("startTime", "1790100000000"), ("endTime", "1790200000000")],
            "GET",
            "/sapi/v1/equity/option/trade/history",
        ),
        private(
            "get_equity_option_positions",
            &[],
            "GET",
            "/sapi/v1/equity/option/position",
        ),
        private(
            "get_exercisable_equity_options",
            &[],
            "GET",
            "/sapi/v1/equity/option/exercise/exercisable",
        ),
        private(
            "get_equity_option_exercise_detail",
            &[("tranId", "1234567890")],
            "GET",
            "/sapi/v1/equity/option/exercise/detail",
        ),
        private(
            "get_equity_option_exercise_history",
            &[],
            "GET",
            "/sapi/v1/equity/option/exercise/history",
        ),
        private(
            "get_equity_option_settlement_events",
            &[],
            "GET",
            "/sapi/v1/equity/option/event/history",
        ),
        private(
            "get_equity_option_settlement_event_detail",
            &[("eventId", "a7f3c2e1-4b5d-4e8f-9c0a-1b2c3d4e5f60")],
            "GET",
            "/sapi/v1/equity/option/event/detail",
        ),
        private(
            "create_or_renew_equity_option_listen_key",
            &[],
            "POST",
            "/sapi/v1/equity/option/listenKey",
        ),
    ]);
}

#[test]
fn stock_option_listen_key_sends_the_key_and_timestamp_without_a_signature() {
    let request = capture(&private(
        "create_or_renew_equity_option_listen_key",
        &[],
        "POST",
        "/sapi/v1/equity/option/listenKey",
    ));
    assert!(request.contains("timestamp="), "{request}");
    assert!(request.contains("recvWindow=5000"), "{request}");
    assert!(!request.contains("signature="), "{request}");
    assert!(
        request
            .to_ascii_lowercase()
            .contains("x-mbx-apikey: api-key"),
        "{request}"
    );
}

#[test]
fn stock_option_contracts_are_sent_as_written_without_a_timestamp() {
    let request = capture(&public(
        "get_equity_option_exchange_info",
        &[("symbol", "NVDA260930C00100000")],
        "GET",
        "/sapi/v1/equity/option/market/exchangeInfo",
    ));
    assert!(request.contains("symbol=NVDA260930C00100000"), "{request}");
    assert!(!request.contains("timestamp="), "{request}");
}

#[test]
fn stock_options_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "public get_equity_option_contracts",
            &[
                ("underlyingSymbol", "NVDA"),
                ("expirationDate", "2026-9-30"),
            ],
        ),
        (
            "public get_equity_option_contracts",
            &[
                ("underlyingSymbol", "NVDA"),
                ("expirationDate", "2026/09/30"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("positionIntent", "SELL_TO_OPEN"),
                ("quantity", "1"),
                ("price", "1.5"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1.5"),
                ("price", "1.5"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "0.009"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "1.5"),
                ("timeInForce", "GTC"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "1.5"),
                ("quoteAsset", "USDT"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "1.5"),
                ("clientOrderId", "web_2c9c92b74f1e4a7c8f3b9e1a2d3"),
            ],
        ),
        (
            "place_equity_option_order",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("side", "BUY"),
                ("quantity", "1"),
                ("price", "1.5"),
                ("clientOrderId", "web.2c9c92b74f1e4a7c8f3b9e1a2d3c4b5a"),
            ],
        ),
        (
            "exercise_equity_option",
            &[("symbol", "NVDA260930C00100000"), ("quantity", "0.5")],
        ),
        (
            "exercise_equity_option",
            &[
                ("symbol", "NVDA260930C00100000"),
                ("quantity", "1"),
                ("clientOrderId", "web_2c9c92b74f1e4a7c8f3b9e1a2d3c4b5a0"),
            ],
        ),
        ("get_equity_option_order_detail", &[]),
        ("get_equity_option_exercise_detail", &[]),
        (
            "get_equity_option_order_history",
            &[
                ("startTime", "1790100000000"),
                ("endTime", "1790200000000"),
                ("size", "101"),
            ],
        ),
        (
            "get_equity_option_trade_history",
            &[
                ("startTime", "1790100000000"),
                ("endTime", "1790200000000"),
                ("size", "101"),
            ],
        ),
        ("get_equity_option_exercise_history", &[("size", "101")]),
        ("get_equity_option_settlement_events", &[("size", "101")]),
    ]);
}

// VIP CAAS REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/1.0.0/schema.yaml
#[test]
fn vip_caas_routes_match_official_paths() {
    assert_cases(&[
        private(
            "create_vip_caas_fee_group",
            &[
                ("groupName", "Premium Tier"),
                ("makerMarkup", "0.002"),
                ("takerMarkup", "0.003"),
            ],
            "POST",
            "/sapi/v1/vip/caas/commission/fee-groups",
        ),
        private(
            "get_vip_caas_fee_groups",
            &[("pageIndex", "1"), ("pageSize", "10")],
            "GET",
            "/sapi/v1/vip/caas/commission/fee-groups",
        ),
        private(
            "delete_vip_caas_fee_group",
            &[("groupCode", "FG001")],
            "DELETE",
            "/sapi/v1/vip/caas/commission/fee-groups",
        ),
        private(
            "update_vip_caas_fee_group_commission",
            &[
                ("groupCode", "FG001"),
                ("makerMarkup", "0.003"),
                ("takerMarkup", "0.004"),
            ],
            "PUT",
            "/sapi/v1/vip/caas/commission/fee-groups/commission",
        ),
        private(
            "assign_vip_caas_fee_group_members",
            &[
                ("groupCode", "FG001"),
                ("subUserIds", "[2000001,2000002,2000003]"),
            ],
            "POST",
            "/sapi/v1/vip/caas/commission/fee-groups/members",
        ),
        private(
            "unassign_vip_caas_fee_group_members",
            &[("groupCode", "FG001"), ("subUserIds", "[2000001,2000002]")],
            "DELETE",
            "/sapi/v1/vip/caas/commission/fee-groups/members",
        ),
        private(
            "get_vip_caas_fee_group_members",
            &[
                ("groupCode", "FG001"),
                ("pageIndex", "1"),
                ("pageSize", "10"),
            ],
            "GET",
            "/sapi/v1/vip/caas/commission/fee-groups/members",
        ),
        private(
            "get_vip_caas_member_fee_group",
            &[("subUserId", "2000001")],
            "GET",
            "/sapi/v1/vip/caas/commission/member-fee-group",
        ),
        private(
            "get_vip_caas_markup_trade_aggregations",
            &[
                ("startTime", "1654560000000"),
                ("endTime", "1654646400000"),
                ("pageIndex", "1"),
                ("pageSize", "10"),
            ],
            "GET",
            "/sapi/v1/vip/caas/commission/markup-trade-aggregations",
        ),
        private(
            "get_vip_caas_markup_trade_details",
            &[
                ("startTime", "1654560000000"),
                ("endTime", "1654646400000"),
                ("pageIndex", "1"),
                ("pageSize", "10"),
            ],
            "GET",
            "/sapi/v1/vip/caas/commission/markup-trade-details",
        ),
    ]);
}

/// The signed query of a captured request, and whether its signature covers exactly that query.
fn query_signature_matches(request: &str) -> bool {
    let target = request
        .lines()
        .next()
        .and_then(|line| line.split(' ').nth(1))
        .unwrap_or_default();
    let query = target
        .split_once('?')
        .map(|(_, query)| query)
        .unwrap_or_default();
    let Some((unsigned, signature)) = query.rsplit_once("&signature=") else {
        return false;
    };
    crate::crypto::hmac_sha256_hex(b"api-secret", unsigned.as_bytes())
        .is_ok_and(|expected| expected == signature)
}

#[test]
fn vip_caas_json_writes_sign_the_query_and_send_a_json_body() {
    for (name, params, method, path, body) in [
        (
            "update_vip_caas_fee_group_commission",
            &[
                ("groupCode", "FG001"),
                ("makerMarkup", "0.003"),
                ("takerMarkup", "0.004"),
            ][..],
            "PUT",
            "/sapi/v1/vip/caas/commission/fee-groups/commission",
            r#"{"makerMarkup":0.003,"takerMarkup":0.004}"#,
        ),
        (
            "assign_vip_caas_fee_group_members",
            &[("groupCode", "FG001"), ("subUserIds", "[2000001,2000002]")][..],
            "POST",
            "/sapi/v1/vip/caas/commission/fee-groups/members",
            r#"{"subUserIds":[2000001,2000002]}"#,
        ),
        (
            "unassign_vip_caas_fee_group_members",
            &[("groupCode", "FG001"), ("subUserIds", "[2000001]")][..],
            "DELETE",
            "/sapi/v1/vip/caas/commission/fee-groups/members",
            r#"{"subUserIds":[2000001]}"#,
        ),
    ] {
        let request = capture(&private(name, params, method, path));
        let line = request.lines().next().unwrap_or_default();
        assert!(line.contains("groupCode=FG001&timestamp="), "{request}");
        assert!(query_signature_matches(&request), "{request}");
        assert!(request.ends_with(body), "{request}");
        assert!(
            request
                .to_ascii_lowercase()
                .contains("content-type: application/json"),
            "{request}"
        );
    }
}

#[test]
fn vip_caas_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "assign_vip_caas_fee_group_members",
            &[
                ("groupCode", "FG001"),
                ("subUserIds", "[1,2,3,4,5,6,7,8,9,10,11]"),
            ],
        ),
        (
            "assign_vip_caas_fee_group_members",
            &[("groupCode", "FG001"), ("subUserIds", "[\"2000001\"]")],
        ),
        (
            "create_vip_caas_fee_group",
            &[
                ("groupName", "a fee group name over 32 characters"),
                ("makerMarkup", "0.002"),
                ("takerMarkup", "0.003"),
            ],
        ),
        (
            "get_vip_caas_fee_groups",
            &[("pageIndex", "1"), ("pageSize", "101")],
        ),
        (
            "get_vip_caas_fee_group_members",
            &[
                ("groupCode", "FG001"),
                ("pageIndex", "0"),
                ("pageSize", "10"),
            ],
        ),
    ]);
}

// Link Plus REST API: https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/1.0.0/schema.yaml
#[test]
fn link_plus_routes_match_official_paths() {
    assert_cases(&[
        private(
            "get_link_plus_overview",
            &[],
            "GET",
            "/sapi/v1/vip/link-plus/overview",
        ),
        private(
            "get_link_plus_liquidity_program_overview",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/subgroups/overview",
        ),
        private(
            "get_link_plus_liquidity_program_performance",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/subgroups/performance",
        ),
        private(
            "get_link_plus_liquidity_program_weekly_result",
            &[],
            "GET",
            "/sapi/v1/vip/liquidity-programs/subgroups/weekly-result",
        ),
        private(
            "get_link_plus_sub_groups",
            &[],
            "GET",
            "/sapi/v1/vip/link-plus/subgroups/detail",
        ),
    ]);
}

#[test]
fn link_plus_group_ids_repeat_on_the_wire() {
    let request = capture(&private(
        "get_link_plus_sub_groups",
        &[("groupId", "1001"), ("groupId", "1002")],
        "GET",
        "/sapi/v1/vip/link-plus/subgroups/detail",
    ));
    assert!(request.contains("groupId=1001&groupId=1002"), "{request}");
}

#[test]
fn link_plus_documented_rules_are_checked_before_sending() {
    assert_rejected_offline(&[
        (
            "get_link_plus_sub_groups",
            &[
                ("groupId", "1001"),
                ("groupId", "1002"),
                ("groupId", "1003"),
                ("groupId", "1004"),
                ("groupId", "1005"),
                ("groupId", "1006"),
                ("groupId", "1007"),
                ("groupId", "1008"),
                ("groupId", "1009"),
                ("groupId", "1010"),
                ("groupId", "1011"),
                ("groupId", "1012"),
                ("groupId", "1013"),
                ("groupId", "1014"),
                ("groupId", "1015"),
                ("groupId", "1016"),
                ("groupId", "1017"),
                ("groupId", "1018"),
                ("groupId", "1019"),
                ("groupId", "1020"),
                ("groupId", "1021"),
                ("groupId", "1022"),
                ("groupId", "1023"),
                ("groupId", "1024"),
                ("groupId", "1025"),
                ("groupId", "1026"),
                ("groupId", "1027"),
                ("groupId", "1028"),
                ("groupId", "1029"),
                ("groupId", "1030"),
                ("groupId", "1031"),
                ("groupId", "1032"),
                ("groupId", "1033"),
                ("groupId", "1034"),
                ("groupId", "1035"),
                ("groupId", "1036"),
                ("groupId", "1037"),
                ("groupId", "1038"),
                ("groupId", "1039"),
                ("groupId", "1040"),
                ("groupId", "1041"),
                ("groupId", "1042"),
                ("groupId", "1043"),
                ("groupId", "1044"),
                ("groupId", "1045"),
                ("groupId", "1046"),
                ("groupId", "1047"),
                ("groupId", "1048"),
                ("groupId", "1049"),
                ("groupId", "1050"),
                ("groupId", "1051"),
            ],
        ),
        (
            "get_link_plus_liquidity_program_overview",
            &[("groupId", "group")],
        ),
    ]);
}
