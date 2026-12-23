//! Offline request-building coverage for every Lighter REST route and signed transaction.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Read, Write};
use std::net::TcpListener;
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::Result;
use crate::http::block_on;
use crate::product_table::{MarketInfo, ProductTable};

use super::helpers::LighterClient;

const ACCOUNT: u64 = 12;
const API_KEY: u64 = 3;
const CHAIN_ID: u64 = 304;
const TOKEN: &str = "test-token";

#[derive(Debug)]
struct Recorded {
    method: String,
    path: String,
    query: Vec<(String, String)>,
    headers: BTreeMap<String, String>,
    body: String,
}

impl Recorded {
    fn form(&self) -> Vec<(String, String)> {
        url::form_urlencoded::parse(self.body.as_bytes())
            .into_owned()
            .collect()
    }

    fn form_value(&self, key: &str) -> Option<String> {
        self.form()
            .into_iter()
            .find_map(|(candidate, value)| (candidate == key).then_some(value))
    }
}

/// Serves `responses.len()` sequential requests and records each one.
fn serve(responses: Vec<&'static str>) -> (String, JoinHandle<Vec<Recorded>>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.set_nonblocking(true).expect("nonblocking");
    let address = listener.local_addr().expect("address");
    let handle = thread::spawn(move || {
        let mut recorded = Vec::new();
        for response_body in responses {
            let deadline = Instant::now() + Duration::from_secs(10);
            let (mut stream, _) = loop {
                match listener.accept() {
                    Ok(connection) => break connection,
                    Err(error) if error.kind() == ErrorKind::WouldBlock => {
                        assert!(Instant::now() < deadline, "no request received");
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("accept failed: {error}"),
                }
            };
            stream.set_nonblocking(false).expect("blocking stream");
            stream
                .set_read_timeout(Some(Duration::from_secs(10)))
                .expect("read timeout");
            let mut raw = Vec::new();
            let mut buffer = [0u8; 8192];
            loop {
                let size = stream.read(&mut buffer).expect("read");
                assert!(size > 0, "connection closed early");
                raw.extend_from_slice(&buffer[..size]);
                let text = String::from_utf8_lossy(&raw).into_owned();
                if let Some((head, body)) = text.split_once("\r\n\r\n") {
                    let length = head
                        .lines()
                        .find_map(|line| {
                            line.to_ascii_lowercase()
                                .strip_prefix("content-length: ")
                                .and_then(|value| value.trim().parse::<usize>().ok())
                        })
                        .unwrap_or(0);
                    if body.len() >= length {
                        break;
                    }
                }
            }
            let response = format!(
                "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                response_body.len(),
                response_body
            );
            stream.write_all(response.as_bytes()).expect("write");
            let text = String::from_utf8_lossy(&raw).into_owned();
            let (head, body) = text.split_once("\r\n\r\n").expect("http request");
            let mut lines = head.lines();
            let request_line = lines.next().unwrap_or_default();
            let mut parts = request_line.split_whitespace();
            let method = parts.next().unwrap_or_default().to_string();
            let target = parts.next().unwrap_or_default();
            let (path, query) = target.split_once('?').unwrap_or((target, ""));
            let headers = lines
                .filter_map(|line| line.split_once(':'))
                .map(|(key, value)| (key.trim().to_ascii_lowercase(), value.trim().to_string()))
                .collect();
            recorded.push(Recorded {
                method,
                path: path.to_string(),
                query: url::form_urlencoded::parse(query.as_bytes())
                    .into_owned()
                    .collect(),
                headers,
                body: body.to_string(),
            });
        }
        recorded
    });
    (format!("http://{address}"), handle)
}

fn pairs(values: &[(&str, &str)]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect()
}

fn owned(values: &[(&str, &str)]) -> Vec<(String, String)> {
    pairs(values)
}

fn public_client(base_url: String) -> LighterClient {
    LighterClient::with_base_url(Duration::from_secs(10), base_url).expect("client")
}

fn account_client(base_url: String) -> LighterClient {
    LighterClient::with_base_url_and_credentials(
        Duration::from_secs(10),
        base_url,
        Some(ACCOUNT),
        None,
        None,
    )
    .expect("client")
}

fn signing_client(base_url: String) -> LighterClient {
    LighterClient::with_base_url_credentials_and_chain_id(
        Duration::from_secs(10),
        base_url,
        CHAIN_ID,
        Some(ACCOUNT),
        Some(API_KEY),
        Some("01".to_string() + &"00".repeat(39)),
    )
    .expect("client")
}

fn record_public(method: &'static str, params: &[(&str, &str)]) -> Recorded {
    let (base_url, server) = serve(vec!["{\"code\":200}"]);
    let client = public_client(base_url);
    let params = pairs(params);
    block_on(async move { client.public_request(method, params).await }).expect(method);
    server.join().expect("server").pop().expect("request")
}

fn record_private(method: &'static str, params: &[(&str, &str)]) -> Recorded {
    let (base_url, server) = serve(vec!["{\"code\":200}"]);
    let client = account_client(base_url);
    let params = pairs(params);
    block_on(async move { client.private_request(method, params).await }).expect(method);
    server.join().expect("server").pop().expect("request")
}

#[test]
fn public_routes_follow_official_paths_and_query_names() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&'static str, Vec<(&str, &str)>, &str, Vec<(&str, &str)>)> = vec![
        ("get_status", vec![], "/", vec![]),
        ("get_info", vec![], "/info", vec![]),
        ("get_announcement", vec![], "/api/v1/announcement", vec![]),
        ("get_system_config", vec![], "/api/v1/systemConfig", vec![]),
        (
            "get_layer1_basic_info",
            vec![],
            "/api/v1/layer1BasicInfo",
            vec![],
        ),
        ("get_funding_rates", vec![], "/api/v1/funding-rates", vec![]),
        (
            "get_exchange_stats",
            vec![],
            "/api/v1/exchangeStats",
            vec![],
        ),
        (
            "get_deposit_networks",
            vec![],
            "/api/v1/deposit/networks",
            vec![],
        ),
        (
            "get_fastbridge_info",
            vec![],
            "/api/v1/fastbridge/info",
            vec![],
        ),
        ("get_lease_options", vec![], "/api/v1/leaseOptions", vec![]),
        (
            "get_withdrawal_delay",
            vec![],
            "/api/v1/withdrawalDelay",
            vec![],
        ),
        ("get_token_list", vec![], "/api/v1/tokenlist", vec![]),
        ("get_asset_details", vec![], "/api/v1/assetDetails", vec![]),
        (
            "get_asset_details",
            vec![("asset_id", "3")],
            "/api/v1/assetDetails",
            vec![("asset_id", "3")],
        ),
        (
            "get_order_book_details",
            vec![("market_id", "1"), ("filter", "perp")],
            "/api/v1/orderBookDetails",
            vec![("market_id", "1"), ("filter", "perp")],
        ),
        (
            "get_order_books",
            vec![("filter", "spot")],
            "/api/v1/orderBooks",
            vec![("filter", "spot")],
        ),
        (
            "get_order_book_orders",
            vec![("market_id", "1"), ("limit", "250")],
            "/api/v1/orderBookOrders",
            vec![("market_id", "1"), ("limit", "250")],
        ),
        (
            "get_recent_trades",
            vec![("market_id", "2"), ("limit", "100")],
            "/api/v1/recentTrades",
            vec![("market_id", "2"), ("limit", "100")],
        ),
        (
            "get_trades",
            vec![
                ("sort_by", "timestamp"),
                ("limit", "10"),
                ("market_id", "1"),
                ("from", "1700000000000"),
                ("type", "liquidation"),
                ("role", "maker"),
                ("aggregate", "true"),
            ],
            "/api/v1/trades",
            vec![
                ("market_id", "1"),
                ("sort_by", "timestamp"),
                ("from", "1700000000000"),
                ("role", "maker"),
                ("type", "liquidation"),
                ("limit", "10"),
                ("aggregate", "true"),
            ],
        ),
        (
            "get_candles",
            vec![
                ("market_id", "1"),
                ("resolution", "1w"),
                ("start_timestamp", "1000"),
                ("end_timestamp", "2000"),
                ("count_back", "5"),
                ("set_timestamp_to_end", "true"),
            ],
            "/api/v1/candles",
            vec![
                ("market_id", "1"),
                ("resolution", "1w"),
                ("start_timestamp", "1000"),
                ("end_timestamp", "2000"),
                ("count_back", "5"),
                ("set_timestamp_to_end", "true"),
            ],
        ),
        (
            "get_fundings",
            vec![
                ("market_id", "1"),
                ("resolution", "1h"),
                ("start_timestamp", "1000"),
                ("end_timestamp", "2000"),
                ("count_back", "5"),
            ],
            "/api/v1/fundings",
            vec![
                ("market_id", "1"),
                ("resolution", "1h"),
                ("start_timestamp", "1000"),
                ("end_timestamp", "2000"),
                ("count_back", "5"),
            ],
        ),
        (
            "get_execute_stats",
            vec![("period", "w")],
            "/api/v1/executeStats",
            vec![("period", "w")],
        ),
        (
            "get_exchange_metrics",
            vec![
                ("period", "d"),
                ("kind", "volume"),
                ("filter", "byMarket"),
                ("value", "1"),
            ],
            "/api/v1/exchangeMetrics",
            vec![
                ("period", "d"),
                ("kind", "volume"),
                ("filter", "byMarket"),
                ("value", "1"),
            ],
        ),
        (
            "get_account",
            vec![("by", "index"), ("value", "12"), ("active_only", "true")],
            "/api/v1/account",
            vec![("by", "index"), ("value", "12"), ("active_only", "true")],
        ),
        (
            "get_accounts_by_l1_address",
            vec![("l1_address", "0xabc")],
            "/api/v1/accountsByL1Address",
            vec![("l1_address", "0xabc")],
        ),
        (
            "get_api_keys",
            vec![("account_index", "12"), ("api_key_index", "3")],
            "/api/v1/apikeys",
            vec![("account_index", "12"), ("api_key_index", "3")],
        ),
        (
            "get_price_oracle_info",
            vec![("symbol", "ETH")],
            "/api/v1/priceOracleInfo",
            vec![("symbol", "ETH")],
        ),
        (
            "get_binary_options_events",
            vec![
                ("market_ids", "101,102"),
                ("active", "true"),
                ("limit", "20"),
                ("event_kind", "recurrent"),
                ("sort", "start_at"),
                ("order", "asc"),
            ],
            "/api/v1/events",
            vec![
                ("market_ids", "101,102"),
                ("active", "true"),
                ("limit", "20"),
                ("event_kind", "recurrent"),
                ("sort", "start_at"),
                ("order", "asc"),
            ],
        ),
        (
            "get_fee_tiers",
            vec![("filter", "bo")],
            "/api/v1/feeTiers",
            vec![("filter", "bo")],
        ),
        (
            "get_up_down_candles",
            vec![
                ("symbol", "btc"),
                ("duration", "5m"),
                ("resolution", "30s"),
                ("start_timestamp", "1700000000"),
                ("end_timestamp", "1700003600"),
                ("limit", "120"),
            ],
            "/api/v1/upDownCandles",
            vec![
                ("symbol", "btc"),
                ("duration", "5m"),
                ("resolution", "30s"),
                ("start_timestamp", "1700000000"),
                ("end_timestamp", "1700003600"),
                ("limit", "120"),
            ],
        ),
        (
            "get_points_leaderboard",
            vec![("type", "weekly")],
            "/api/v1/leaderboard",
            vec![("type", "weekly")],
        ),
        (
            "get_partner_stats_v2",
            vec![
                ("account_indexes", "123,456,123"),
                ("start_timestamp", "1700000000000"),
                ("end_timestamp", "1700086400000"),
            ],
            "/api/v2/partnerStats",
            vec![
                ("account_indexes", "123,456,123"),
                ("start_timestamp", "1700000000000"),
                ("end_timestamp", "1700086400000"),
            ],
        ),
    ];
    for (method, params, path, expected_query) in cases {
        let recorded = record_public(method, &params);
        assert_eq!(recorded.method, "GET", "{method}");
        assert_eq!(recorded.path, path, "{method}");
        let mut actual = recorded.query.clone();
        actual.sort();
        let mut expected = owned(&expected_query);
        expected.sort();
        assert_eq!(actual, expected, "{method}");
        assert!(!recorded.headers.contains_key("authorization"), "{method}");
    }
}

#[test]
fn public_routes_forward_optional_authorization_header() {
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&'static str, Vec<(&str, &str)>, &str)> = vec![
        (
            "get_account_metadata",
            vec![("by", "index"), ("value", "12"), ("authorization", TOKEN)],
            "/api/v1/accountMetadata",
        ),
        (
            "get_public_pools_metadata",
            vec![
                ("index", "0"),
                ("limit", "10"),
                ("filter", "all"),
                ("authorization", TOKEN),
            ],
            "/api/v1/publicPoolsMetadata",
        ),
        (
            "get_pnl",
            vec![
                ("by", "index"),
                ("value", "12"),
                ("resolution", "1h"),
                ("start_timestamp", "1000"),
                ("end_timestamp", "2000"),
                ("count_back", "5"),
                ("ignore_transfers", "true"),
                ("authorization", TOKEN),
            ],
            "/api/v1/pnl",
        ),
        (
            "get_tokens",
            vec![("account_index", "12"), ("authorization", TOKEN)],
            "/api/v1/tokens",
        ),
        (
            "get_api_keys",
            vec![("account_index", "12"), ("authorization", TOKEN)],
            "/api/v1/apikeys",
        ),
        (
            "get_points_leaderboard",
            vec![
                ("type", "competition"),
                ("competition_id", "c1"),
                ("authorization", TOKEN),
            ],
            "/api/v1/leaderboard",
        ),
        (
            "get_trades",
            vec![
                ("sort_by", "trade_id"),
                ("limit", "5"),
                ("account_index", "12"),
                ("authorization", TOKEN),
            ],
            "/api/v1/trades",
        ),
    ];
    for (method, params, path) in cases {
        let recorded = record_public(method, &params);
        assert_eq!(recorded.path, path, "{method}");
        assert_eq!(
            recorded.headers.get("authorization").map(String::as_str),
            Some(TOKEN),
            "{method}"
        );
        assert!(
            !recorded.query.iter().any(|(key, _)| key == "authorization"),
            "{method} must not leak authorization into the query"
        );
    }
}

#[test]
fn private_routes_follow_official_paths_and_attach_auth() {
    let auth = ("authorization", TOKEN);
    #[allow(clippy::type_complexity)]
    let cases: Vec<(&'static str, Vec<(&str, &str)>, &str, Vec<(&str, &str)>)> = vec![
        (
            "get_account_limits",
            vec![auth],
            "/api/v1/accountLimits",
            vec![("account_index", "12")],
        ),
        (
            "get_live_points_total",
            vec![auth],
            "/api/v1/livePoints/total",
            vec![("account_index", "12")],
        ),
        (
            "get_binary_options_pnl",
            vec![("event_id", "5"), ("limit", "10"), auth],
            "/api/v1/portfolio/boPnl",
            vec![("account_index", "12"), ("event_id", "5"), ("limit", "10")],
        ),
        (
            "get_account_active_orders",
            vec![("market_id", "1"), auth],
            "/api/v1/accountActiveOrders",
            vec![("market_id", "1"), ("account_index", "12")],
        ),
        (
            "get_account_inactive_orders",
            vec![
                ("limit", "50"),
                ("market_id", "1"),
                ("ask_filter", "1"),
                auth,
            ],
            "/api/v1/accountInactiveOrders",
            vec![
                ("market_id", "1"),
                ("ask_filter", "1"),
                ("limit", "50"),
                ("account_index", "12"),
            ],
        ),
        (
            "get_deposit_history",
            vec![("l1_address", "0xabc"), ("filter", "pending"), auth],
            "/api/v1/deposit/history",
            vec![
                ("l1_address", "0xabc"),
                ("filter", "pending"),
                ("account_index", "12"),
            ],
        ),
        (
            "get_fastwithdraw_info",
            vec![auth],
            "/api/v1/fastwithdraw/info",
            vec![("account_index", "12")],
        ),
        (
            "get_l1_metadata",
            vec![("l1_address", "0xabc"), auth],
            "/api/v1/l1Metadata",
            vec![("l1_address", "0xabc")],
        ),
        (
            "get_liquidations",
            vec![("limit", "10"), auth],
            "/api/v1/liquidations",
            vec![("limit", "10"), ("account_index", "12")],
        ),
        (
            "get_referral_points",
            vec![auth],
            "/api/v1/referral/points",
            vec![("account_index", "12")],
        ),
        (
            "get_referral_user_referrals",
            vec![("l1_address", "0xabc"), ("limit", "300"), auth],
            "/api/v1/referral/userReferrals",
            vec![("l1_address", "0xabc"), ("limit", "300")],
        ),
        (
            "get_transfer_history",
            vec![("type", "L2Transfer"), ("type", "L2MintShares"), auth],
            "/api/v1/transfer/history",
            vec![
                ("type", "L2Transfer"),
                ("type", "L2MintShares"),
                ("account_index", "12"),
            ],
        ),
        (
            "get_transfer_fee_info",
            vec![("to_account_index", "13"), auth],
            "/api/v1/transferFeeInfo",
            vec![("to_account_index", "13"), ("account_index", "12")],
        ),
        (
            "get_withdraw_history",
            vec![("filter", "claimable"), auth],
            "/api/v1/withdraw/history",
            vec![("filter", "claimable"), ("account_index", "12")],
        ),
        (
            "get_position_funding",
            vec![("limit", "10"), ("side", "long"), auth],
            "/api/v1/positionFunding",
            vec![("limit", "10"), ("side", "long"), ("account_index", "12")],
        ),
        (
            "get_leases",
            vec![("limit", "10"), auth],
            "/api/v1/leases",
            vec![("limit", "10"), ("account_index", "12")],
        ),
        (
            "get_maker_only_api_keys",
            vec![auth],
            "/api/v1/getMakerOnlyApiKeys",
            vec![("account_index", "12")],
        ),
    ];
    for (method, params, path, expected_query) in cases {
        let recorded = record_private(method, &params);
        assert_eq!(recorded.method, "GET", "{method}");
        assert_eq!(recorded.path, path, "{method}");
        let mut actual = recorded.query.clone();
        actual.sort();
        let mut expected = owned(&expected_query);
        expected.sort();
        assert_eq!(actual, expected, "{method}");
        assert_eq!(
            recorded.headers.get("authorization").map(String::as_str),
            Some(TOKEN),
            "{method}"
        );
    }
}

#[test]
fn partner_stats_and_next_nonce_use_configured_indexes_without_auth() {
    let recorded = record_private(
        "get_partner_stats",
        &[("start_timestamp", "1000"), ("end_timestamp", "2000")],
    );
    assert_eq!(recorded.path, "/api/v1/partnerStats");
    assert!(
        recorded
            .query
            .contains(&("account_index".into(), "12".into()))
    );
    assert!(!recorded.headers.contains_key("authorization"));

    let (base_url, server) = serve(vec!["{\"code\":200,\"nonce\":7}"]);
    let client = signing_client(base_url);
    block_on(async move { client.private_request("get_next_nonce", Vec::new()).await })
        .expect("next nonce");
    let recorded = server.join().expect("server").pop().expect("request");
    assert_eq!(recorded.path, "/api/v1/nextNonce");
    assert_eq!(
        recorded.query,
        owned(&[("account_index", "12"), ("api_key_index", "3")])
    );
}

#[test]
fn guild_routes_follow_the_api_reference() {
    let recorded = record_public("get_guild_duels", &[("status", "open"), ("limit", "100")]);
    assert_eq!(recorded.path, "/api/v1/guild/duel/list");
    assert_eq!(
        recorded.query,
        owned(&[("status", "open"), ("limit", "100")])
    );
    assert!(!recorded.headers.contains_key("authorization"));
    let recorded = record_private(
        "get_my_guild_duel",
        &[
            ("account_index", "12"),
            ("duel_id", "5"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(recorded.path, "/api/v1/guild/myDuel");
    assert_eq!(
        recorded.query,
        owned(&[("account_index", "12"), ("duel_id", "5")])
    );
    assert_eq!(
        recorded.headers.get("authorization").map(String::as_str),
        Some(TOKEN)
    );

    let client = public_client("http://127.0.0.1:9".to_string());
    let challenge = [
        ("account_index", "12"),
        ("metric", "pnl_sqrt_capital"),
        ("stake_amount", "1000000000"),
        ("start_time", "1797494400000"),
        ("duration_secs", "172800"),
        ("min_members", "3"),
        ("authorization", TOKEN),
    ];
    for (key, value) in [
        ("metric", "volume"),
        ("stake_amount", "999999999"),
        ("duration_secs", "172801"),
        ("duration_secs", "608400"),
        ("min_members", "0"),
        ("offer_id", "1"),
    ] {
        let mut params = challenge.to_vec();
        params.retain(|(name, _)| *name != key);
        params.push((key, value));
        let params = pairs(&params);
        let client = client.clone();
        let error = block_on(async move {
            client
                .private_request("create_guild_duel_challenge", params)
                .await
        })
        .expect_err(value);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
    for (method, params) in [
        ("get_guilds", vec![("limit", "101")]),
        ("get_guilds", vec![("offset", "100001")]),
        ("get_guild", vec![]),
        ("get_guild_leaderboard", vec![("time_window", "1y")]),
        ("get_guild_duels", vec![("status", "active")]),
        ("get_guild_duel", vec![("duel_id", "0")]),
        ("get_guild_membership", vec![("account_index", "12")]),
    ] {
        let (client, params) = (client.clone(), pairs(&params));
        let error =
            block_on(async move { client.public_request(method, params).await }).expect_err(method);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
}

#[test]
fn send_tx_routes_post_form_bodies() {
    let (base_url, server) = serve(vec!["{\"code\":200}", "{\"code\":200}"]);
    let client = public_client(base_url);
    block_on(async move {
        client
            .private_request(
                "send_tx",
                pairs(&[
                    ("tx_type", "14"),
                    ("tx_info", "{\"Nonce\":1}"),
                    ("price_protection", "false"),
                ]),
            )
            .await?;
        client
            .private_request(
                "send_tx_batch",
                pairs(&[("tx_types", "[14,15]"), ("tx_infos", "[{},{}]")]),
            )
            .await
    })
    .expect("send tx");
    let recorded = server.join().expect("server");
    assert_eq!(recorded[0].method, "POST");
    assert_eq!(recorded[0].path, "/api/v1/sendTx");
    assert_eq!(
        recorded[0].form(),
        owned(&[
            ("tx_type", "14"),
            ("tx_info", "{\"Nonce\":1}"),
            ("price_protection", "false"),
        ])
    );
    assert!(
        recorded[0]
            .headers
            .get("content-type")
            .is_some_and(|value| value.starts_with("application/x-www-form-urlencoded"))
    );
    assert_eq!(recorded[1].path, "/api/v1/sendTxBatch");
    assert_eq!(
        recorded[1].form(),
        owned(&[("tx_types", "[14,15]"), ("tx_infos", "[{},{}]")])
    );
}

fn submitted_tx(method: &'static str, params: &[(&str, &str)]) -> (u64, Value, Recorded) {
    let (base_url, server) = serve(vec!["{\"code\":200}"]);
    let client = signing_client(base_url);
    let params = pairs(params);
    block_on(async move { client.private_request(method, params).await }).expect(method);
    let recorded = server.join().expect("server").pop().expect("request");
    assert_eq!(recorded.method, "POST", "{method}");
    assert_eq!(recorded.path, "/api/v1/sendTx", "{method}");
    let tx_type = recorded
        .form_value("tx_type")
        .expect("tx_type")
        .parse::<u64>()
        .expect("numeric tx_type");
    let tx_info: Value =
        serde_json::from_str(&recorded.form_value("tx_info").expect("tx_info")).expect("json");
    assert_eq!(tx_info["AccountIndex"], ACCOUNT, "{method}");
    assert_eq!(tx_info["ApiKeyIndex"], API_KEY, "{method}");
    assert_eq!(tx_info["Nonce"], 55, "{method}");
    assert!(tx_info["ExpiredAt"].as_u64().is_some(), "{method}");
    assert!(
        tx_info["Sig"].as_str().is_some_and(|sig| !sig.is_empty()),
        "{method}"
    );
    (tx_type, tx_info, recorded)
}

#[test]
fn signed_transactions_use_official_tx_types_and_fields() {
    let (tx_type, info, recorded) = submitted_tx(
        "create_order",
        &[
            ("market_index", "1"),
            ("client_order_index", "42"),
            ("base_amount", "1000"),
            ("price", "250000"),
            ("is_ask", "true"),
            ("order_type", "0"),
            ("time_in_force", "1"),
            ("order_expiry", "1900000000000"),
            ("nonce", "55"),
            ("price_protection", "true"),
        ],
    );
    assert_eq!(tx_type, 14);
    assert_eq!(info["MarketIndex"], 1);
    assert_eq!(info["ClientOrderIndex"], 42);
    assert_eq!(info["BaseAmount"], 1000);
    assert_eq!(info["Price"], 250000);
    assert_eq!(info["IsAsk"], 1);
    assert_eq!(info["Type"], 0);
    assert_eq!(info["TimeInForce"], 1);
    assert_eq!(info["ReduceOnly"], 0);
    assert_eq!(info["TriggerPrice"], 0);
    assert_eq!(info["OrderExpiry"], 1_900_000_000_000_u64);
    assert!(info["L2TxAttributes"].is_null());
    assert_eq!(
        recorded.form_value("price_protection").as_deref(),
        Some("true")
    );

    let (tx_type, info, _) = submitted_tx(
        "create_order",
        &[
            ("market_index", "0"),
            ("client_order_index", "1"),
            ("base_amount", "10"),
            ("price", "100"),
            ("is_ask", "false"),
            ("order_type", "1"),
            ("time_in_force", "0"),
            ("order_expiry", "0"),
            ("reduce_only", "true"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 14);
    assert_eq!(info["Type"], 1);
    assert_eq!(info["TimeInForce"], 0);
    assert_eq!(info["OrderExpiry"], 0);
    assert_eq!(info["ReduceOnly"], 1);

    let (tx_type, info, _) = submitted_tx(
        "create_order",
        &[
            ("market_index", "1"),
            ("client_order_index", "2"),
            ("base_amount", "10"),
            ("price", "90"),
            ("is_ask", "true"),
            ("order_type", "2"),
            ("time_in_force", "0"),
            ("trigger_price", "95"),
            ("order_expiry", "1900000000000"),
            ("reduce_only", "true"),
            ("nonce", "55"),
            ("self_trade_behavior_mode", "1"),
        ],
    );
    assert_eq!(tx_type, 14);
    assert_eq!(info["Type"], 2);
    assert_eq!(info["TriggerPrice"], 95);
    assert_eq!(info["L2TxAttributes"]["6"], 1);

    let (tx_type, info, _) = submitted_tx(
        "cancel_order",
        &[
            ("market_index", "1"),
            ("order_index", "99"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 15);
    assert_eq!(info["MarketIndex"], 1);
    assert_eq!(info["Index"], 99);

    let (tx_type, info, _) = submitted_tx(
        "modify_order",
        &[
            ("market_index", "1"),
            ("order_index", "99"),
            ("base_amount", "20"),
            ("price", "101"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 17);
    assert_eq!(info["Index"], 99);
    assert_eq!(info["BaseAmount"], 20);
    assert_eq!(info["Price"], 101);
    assert_eq!(info["TriggerPrice"], 0);

    let (tx_type, info, _) = submitted_tx(
        "cancel_all_orders",
        &[
            ("time_in_force", "1"),
            ("timestamp_ms", "1900000000000"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 16);
    assert_eq!(info["TimeInForce"], 1);
    assert_eq!(info["Time"], 1_900_000_000_000_u64);

    let (tx_type, info, _) = submitted_tx(
        "cancel_all_orders",
        &[
            ("time_in_force", "0"),
            ("timestamp_ms", "0"),
            ("cancel_all_market_index", "7"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 16);
    assert_eq!(info["L2TxAttributes"]["5"], 7);

    let (tx_type, info, _) = submitted_tx(
        "update_leverage",
        &[
            ("market_index", "1"),
            ("fraction", "500"),
            ("margin_mode", "1"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 20);
    assert_eq!(info["InitialMarginFraction"], 500);
    assert_eq!(info["MarginMode"], 1);

    let (tx_type, info, _) = submitted_tx(
        "update_margin",
        &[
            ("market_index", "1"),
            ("usdc_amount", "-1500000"),
            ("direction", "0"),
            ("nonce", "55"),
        ],
    );
    assert_eq!(tx_type, 29);
    assert_eq!(info["USDCAmount"], -1_500_000);
    assert_eq!(info["Direction"], 0);
}

#[test]
fn signed_transactions_fetch_next_nonce_when_not_supplied() {
    let (base_url, server) = serve(vec!["{\"code\":200,\"nonce\":\"77\"}", "{\"code\":200}"]);
    let client = signing_client(base_url);
    block_on(async move {
        client
            .private_request(
                "cancel_order",
                pairs(&[("market_index", "1"), ("order_index", "5")]),
            )
            .await
    })
    .expect("cancel");
    let recorded = server.join().expect("server");
    assert_eq!(recorded[0].path, "/api/v1/nextNonce");
    assert_eq!(
        recorded[0].query,
        owned(&[("account_index", "12"), ("api_key_index", "3")])
    );
    assert_eq!(recorded[1].path, "/api/v1/sendTx");
    let info: Value =
        serde_json::from_str(&recorded[1].form_value("tx_info").expect("tx_info")).expect("json");
    assert_eq!(info["Nonce"], 77);
}

#[test]
fn sign_only_methods_return_signed_transactions_without_network() {
    let client = signing_client("http://127.0.0.1:1".to_string());
    for (method, params, tx_type) in [
        (
            "sign_create_order",
            vec![
                ("market_index", "1"),
                ("client_order_index", "1"),
                ("base_amount", "1"),
                ("price", "1"),
                ("is_ask", "false"),
                ("order_type", "0"),
                ("time_in_force", "2"),
                ("nonce", "1"),
            ],
            14,
        ),
        (
            "sign_cancel_order",
            vec![("market_index", "1"), ("order_index", "1"), ("nonce", "1")],
            15,
        ),
        (
            "sign_modify_order",
            vec![
                ("market_index", "1"),
                ("order_index", "1"),
                ("base_amount", "1"),
                ("price", "1"),
                ("nonce", "1"),
            ],
            17,
        ),
        (
            "sign_cancel_all_orders",
            vec![
                ("time_in_force", "2"),
                ("timestamp_ms", "0"),
                ("nonce", "1"),
            ],
            16,
        ),
        (
            "sign_update_leverage",
            vec![
                ("market_index", "1"),
                ("fraction", "1000"),
                ("margin_mode", "0"),
                ("nonce", "1"),
            ],
            20,
        ),
        (
            "sign_update_margin",
            vec![
                ("market_index", "1"),
                ("usdc_amount", "1"),
                ("direction", "1"),
                ("nonce", "1"),
            ],
            29,
        ),
    ] {
        let client = client.clone();
        let params = pairs(&params);
        let signed = block_on(async move { client.sign_request(method, params).await })
            .unwrap_or_else(|error| panic!("{method}: {error}"));
        assert_eq!(signed.tx_type, tx_type, "{method}");
        assert_eq!(signed.tx_hash.len(), 80, "{method}");
        let info: Value = serde_json::from_str(&signed.tx_info).expect("tx_info json");
        assert_eq!(info["Nonce"], 1, "{method}");
        assert!(info["Sig"].as_str().is_some(), "{method}");
    }
}

#[test]
fn signed_transactions_reject_invalid_parameters_before_network() {
    let client = signing_client("http://127.0.0.1:1".to_string());
    let order = |extra: &[(&'static str, &'static str)]| {
        let mut params = vec![
            ("market_index", "1"),
            ("client_order_index", "1"),
            ("base_amount", "1"),
            ("price", "1"),
            ("is_ask", "false"),
            ("order_type", "0"),
            ("time_in_force", "1"),
            ("nonce", "1"),
        ];
        for &(key, value) in extra {
            if let Some(existing) = params.iter_mut().find(|(candidate, _)| *candidate == key) {
                existing.1 = value;
            } else {
                params.push((key, value));
            }
        }
        params
    };
    for (method, params) in [
        // Market orders must be IOC with a zero expiry; an explicit non-zero expiry is rejected.
        (
            "create_order",
            order(&[
                ("order_type", "1"),
                ("time_in_force", "0"),
                ("order_expiry", "1900000000000"),
            ]),
        ),
        ("create_order", order(&[("market_index", "255")])),
        ("create_order", order(&[("market_index", "32768")])),
        ("create_order", order(&[("market_index", "-1")])),
        ("create_order", order(&[("price", "0")])),
        ("create_order", order(&[("base_amount", "0")])),
        ("create_order", order(&[("time_in_force", "3")])),
        ("create_order", order(&[("order_type", "2")])),
        ("create_order", order(&[("nonce", "-1")])),
        ("create_order", order(&[("product_symbol", "1")])),
        ("create_order", order(&[("unexpected", "1")])),
        ("create_order", order(&[("integrator_taker_fee", "10")])),
        (
            "cancel_order",
            vec![
                ("market_index", "255"),
                ("order_index", "1"),
                ("nonce", "1"),
            ],
        ),
        (
            "cancel_all_orders",
            vec![
                ("time_in_force", "0"),
                ("timestamp_ms", "0"),
                ("cancel_all_market_index", "32768"),
                ("nonce", "1"),
            ],
        ),
        (
            "cancel_order",
            vec![("market_index", "1"), ("order_index", "0"), ("nonce", "1")],
        ),
        (
            "cancel_all_orders",
            vec![
                ("time_in_force", "1"),
                ("timestamp_ms", "0"),
                ("nonce", "1"),
            ],
        ),
        (
            "cancel_all_orders",
            vec![
                ("time_in_force", "1"),
                ("timestamp_ms", "1"),
                ("cancel_all_market_index", "1"),
                ("nonce", "1"),
            ],
        ),
        (
            "update_leverage",
            vec![
                ("market_index", "1"),
                ("fraction", "0"),
                ("margin_mode", "0"),
                ("nonce", "1"),
            ],
        ),
        (
            "update_leverage",
            vec![
                ("market_index", "1"),
                ("fraction", "100"),
                ("margin_mode", "2"),
                ("nonce", "1"),
            ],
        ),
        (
            "update_margin",
            vec![
                ("market_index", "1"),
                ("usdc_amount", "0"),
                ("direction", "0"),
                ("nonce", "1"),
            ],
        ),
        (
            "update_margin",
            vec![
                ("market_index", "1"),
                ("usdc_amount", "1"),
                ("direction", "2"),
                ("nonce", "1"),
            ],
        ),
        ("send_tx", vec![("tx_type", "256"), ("tx_info", "{}")]),
        ("send_tx", vec![("tx_type", "14")]),
        ("send_tx_batch", vec![("tx_types", "[14]")]),
        ("unknown_private_method", vec![]),
    ] {
        let client = client.clone();
        let params = pairs(&params);
        let result = block_on(async move { client.private_request(method, params).await });
        assert!(result.is_err(), "{method} should be rejected");
    }
}

#[test]
fn signed_transactions_require_credentials_and_chain() {
    let client = account_client("http://127.0.0.1:1".to_string());
    let result = block_on(async move {
        client
            .private_request(
                "cancel_order",
                pairs(&[("market_index", "1"), ("order_index", "1"), ("nonce", "1")]),
            )
            .await
    });
    assert!(result.is_err());

    let client = LighterClient::with_base_url_and_credentials(
        Duration::from_secs(10),
        "http://127.0.0.1:1".to_string(),
        Some(ACCOUNT),
        Some(API_KEY),
        Some("01".to_string() + &"00".repeat(39)),
    )
    .expect("client");
    let result = block_on(async move {
        client
            .private_request(
                "cancel_order",
                pairs(&[("market_index", "1"), ("order_index", "1"), ("nonce", "1")]),
            )
            .await
    });
    assert!(result.is_err(), "custom URL without chain id must not sign");
}

#[test]
fn market_and_account_queries_reject_invalid_parameters_before_network() {
    let client = account_client("http://127.0.0.1:1".to_string());
    for (public, method, params) in [
        (true, "get_status", vec![("unexpected", "1")]),
        (true, "get_order_book_orders", vec![("market_id", "1")]),
        (
            true,
            "get_order_book_orders",
            vec![("market_id", "1"), ("limit", "251")],
        ),
        (
            true,
            "get_recent_trades",
            vec![("market_id", "1"), ("limit", "101")],
        ),
        (
            true,
            "get_trades",
            vec![("sort_by", "price"), ("limit", "1")],
        ),
        (
            true,
            "get_candles",
            vec![
                ("market_id", "1"),
                ("resolution", "2m"),
                ("start_timestamp", "1"),
                ("end_timestamp", "2"),
                ("count_back", "1"),
            ],
        ),
        (
            true,
            "get_fundings",
            vec![
                ("market_id", "1"),
                ("resolution", "1h"),
                ("start_timestamp", "3"),
                ("end_timestamp", "2"),
                ("count_back", "1"),
            ],
        ),
        (true, "get_execute_stats", vec![("period", "x")]),
        (true, "get_account", vec![("by", "name"), ("value", "1")]),
        (
            true,
            "get_order_books",
            vec![("market_id", "1"), ("product_symbol", "1")],
        ),
        (true, "unknown_public_method", vec![]),
        (false, "get_account_inactive_orders", vec![("limit", "0")]),
        (false, "get_deposit_history", vec![("filter", "all")]),
        (false, "get_export", vec![("type", "orders")]),
        (false, "get_transfer_history", vec![("type", "L2Withdraw")]),
        (false, "get_liquidations", vec![("limit", "101")]),
        (false, "get_next_nonce", vec![("api_key_index", "255")]),
    ] {
        let client = client.clone();
        let params = pairs(&params);
        let result = block_on(async move {
            if public {
                client.public_request(method, params).await
            } else {
                client.private_request(method, params).await
            }
        });
        assert!(result.is_err(), "{method} should be rejected");
    }
}

fn sign(client: &LighterClient, method: &'static str, params: &[(&str, &str)]) -> Result<Value> {
    let client = client.clone();
    let params = pairs(params);
    let signed = block_on(async move { client.sign_request(method, params).await })?;
    Ok(serde_json::from_str(&signed.tx_info).expect("tx_info json"))
}

fn lighter_row(market_id: &str, product_symbol: &str, product_type: &str) -> MarketInfo {
    MarketInfo {
        exchange: "lighter".to_string(),
        exchange_symbol: market_id.to_string(),
        product_symbol: product_symbol.to_string(),
        product_type: product_type.to_string(),
        exchange_type: product_type.to_string(),
        price_precision: "0.01".to_string(),
        size_precision: "0.001".to_string(),
        min_size: "0.001".to_string(),
        base_currency: "X".to_string(),
        quote_currency: "USDC".to_string(),
        min_notional: "1".to_string(),
        size_per_contract: "1".to_string(),
        ..MarketInfo::default()
    }
}

const LIMIT_ORDER: &[(&str, &str)] = &[
    ("client_order_index", "1"),
    ("base_amount", "1"),
    ("price", "1"),
    ("is_ask", "false"),
    ("order_type", "0"),
    ("time_in_force", "1"),
    ("nonce", "1"),
];

fn with(
    base: &[(&'static str, &'static str)],
    extra: &[(&'static str, &'static str)],
) -> Vec<(&'static str, &'static str)> {
    let mut params = base.to_vec();
    for &(key, value) in extra {
        if let Some(existing) = params.iter_mut().find(|(candidate, _)| *candidate == key) {
            existing.1 = value;
        } else {
            params.push((key, value));
        }
    }
    params
}

#[test]
fn market_ids_follow_lighter_go_bounds_not_legacy_ranges() {
    // lighter-go txtypes: MaxMarketIndex = 32767, NilMarketIndex = 255; 4095 is live perp STONK.
    let client = signing_client("http://127.0.0.1:1".to_string());
    for market in ["0", "254", "256", "2047", "2048", "4095", "32767"] {
        let info = sign(
            &client,
            "sign_create_order",
            &with(LIMIT_ORDER, &[("market_index", market)]),
        )
        .unwrap_or_else(|error| panic!("create {market}: {error}"));
        assert_eq!(info["MarketIndex"].to_string(), market);
        // Without metadata the market type is unknown, so reduce-only is not blocked.
        sign(
            &client,
            "sign_create_order",
            &with(
                LIMIT_ORDER,
                &[("market_index", market), ("reduce_only", "true")],
            ),
        )
        .unwrap_or_else(|error| panic!("reduce-only {market}: {error}"));
        sign(
            &client,
            "sign_cancel_order",
            &[
                ("market_index", market),
                ("order_index", "1"),
                ("nonce", "1"),
            ],
        )
        .unwrap_or_else(|error| panic!("cancel {market}: {error}"));
        sign(
            &client,
            "sign_modify_order",
            &[
                ("market_index", market),
                ("order_index", "1"),
                ("base_amount", "1"),
                ("price", "1"),
                ("nonce", "1"),
            ],
        )
        .unwrap_or_else(|error| panic!("modify {market}: {error}"));
        sign(
            &client,
            "sign_update_leverage",
            &[
                ("market_index", market),
                ("fraction", "1000"),
                ("margin_mode", "0"),
                ("nonce", "1"),
            ],
        )
        .unwrap_or_else(|error| panic!("leverage {market}: {error}"));
        sign(
            &client,
            "sign_update_margin",
            &[
                ("market_index", market),
                ("usdc_amount", "1"),
                ("direction", "1"),
                ("nonce", "1"),
            ],
        )
        .unwrap_or_else(|error| panic!("margin {market}: {error}"));
    }
    let info = sign(
        &client,
        "sign_cancel_all_orders",
        &[
            ("time_in_force", "0"),
            ("timestamp_ms", "0"),
            ("cancel_all_market_index", "4095"),
            ("nonce", "1"),
        ],
    )
    .expect("cancel all 4095");
    assert_eq!(info["L2TxAttributes"]["5"], 4095);
    for market in ["255", "32768", "-1"] {
        assert!(
            sign(
                &client,
                "sign_create_order",
                &with(LIMIT_ORDER, &[("market_index", market)]),
            )
            .is_err(),
            "{market}"
        );
    }
}

#[test]
fn modify_order_signs_the_order_version_attribute() {
    // lighter-go 10278d91 and lighter-python order_version: transaction attribute 8, 0 (nil) to
    // 2^48 - 1; a transaction carries at most NbAttributesPerTx = 4 attributes.
    const MODIFY: &[(&str, &str)] = &[
        ("market_index", "1"),
        ("order_index", "99"),
        ("base_amount", "20"),
        ("price", "101"),
        ("nonce", "1"),
    ];
    let client = signing_client("http://127.0.0.1:1".to_string());
    let info = sign(
        &client,
        "sign_modify_order",
        &with(MODIFY, &[("order_version", "123")]),
    )
    .expect("order version");
    assert_eq!(info["L2TxAttributes"]["8"], 123);
    let info = sign(
        &client,
        "sign_modify_order",
        &with(MODIFY, &[("order_version", "281474976710655")]),
    )
    .expect("largest order version");
    assert_eq!(info["L2TxAttributes"]["8"], 281_474_976_710_655_u64);
    let info = sign(
        &client,
        "sign_modify_order",
        &with(MODIFY, &[("order_version", "0")]),
    )
    .expect("nil order version");
    assert!(info["L2TxAttributes"].is_null());
    for version in ["281474976710656", "-1"] {
        let error = sign(
            &client,
            "sign_modify_order",
            &with(MODIFY, &[("order_version", version)]),
        )
        .expect_err(version);
        assert!(
            error
                .to_string()
                .contains("order_version must be between 0 and"),
            "{version}: {error}"
        );
    }
    let info = sign(
        &client,
        "sign_modify_order",
        &with(
            MODIFY,
            &[
                ("integrator_account_index", "5"),
                ("integrator_taker_fee", "10"),
                ("integrator_maker_fee", "20"),
                ("order_version", "7"),
            ],
        ),
    )
    .expect("four attributes");
    assert_eq!(info["L2TxAttributes"]["1"], 5);
    assert_eq!(info["L2TxAttributes"]["8"], 7);
    let error = sign(
        &client,
        "sign_modify_order",
        &with(
            MODIFY,
            &[
                ("integrator_account_index", "5"),
                ("integrator_taker_fee", "10"),
                ("integrator_maker_fee", "20"),
                ("skip_nonce", "1"),
                ("order_version", "7"),
            ],
        ),
    )
    .expect_err("five attributes");
    assert!(
        error.to_string().contains("at most 4 attributes"),
        "{error}"
    );
}

#[test]
fn spot_restrictions_use_market_metadata() {
    // 4095 is a perp even though it sits in the legacy spot range; 7 is a spot market.
    let table = ProductTable::new(vec![
        lighter_row("4095", "STONK-USDC-SWAP", "swap"),
        lighter_row("7", "ABC-USDC-SPOT", "spot"),
    ]);
    let client = signing_client("http://127.0.0.1:1".to_string()).with_product_table(table);
    let info = sign(
        &client,
        "sign_create_order",
        &with(
            LIMIT_ORDER,
            &[
                ("product_symbol", "STONK-USDC-SWAP"),
                ("reduce_only", "true"),
            ],
        ),
    )
    .expect("perp reduce-only");
    assert_eq!(info["MarketIndex"], 4095);
    sign(
        &client,
        "sign_create_order",
        &with(LIMIT_ORDER, &[("market_index", "7")]),
    )
    .expect("spot limit");
    for params in [
        with(
            LIMIT_ORDER,
            &[("market_index", "7"), ("reduce_only", "true")],
        ),
        with(
            LIMIT_ORDER,
            &[
                ("product_symbol", "ABC-USDC-SPOT"),
                ("order_type", "2"),
                ("time_in_force", "0"),
                ("trigger_price", "1"),
            ],
        ),
    ] {
        assert!(
            sign(&client, "sign_create_order", &params).is_err(),
            "{params:?}"
        );
    }
    for (method, params) in [
        (
            "sign_update_leverage",
            [
                ("market_index", "7"),
                ("fraction", "1000"),
                ("margin_mode", "0"),
                ("nonce", "1"),
            ],
        ),
        (
            "sign_update_margin",
            [
                ("market_index", "7"),
                ("usdc_amount", "1"),
                ("direction", "1"),
                ("nonce", "1"),
            ],
        ),
    ] {
        assert!(sign(&client, method, &params).is_err(), "{method}");
    }
}

#[test]
fn default_order_expiry_matches_order_type_and_time_in_force() {
    let client = signing_client("http://127.0.0.1:1".to_string());
    // Market and IOC limit orders default to expiry 0 (lighter-python DEFAULT_IOC_EXPIRY).
    for extra in [
        vec![("order_type", "1"), ("time_in_force", "0")],
        vec![
            ("order_type", "1"),
            ("time_in_force", "0"),
            ("order_expiry", "-1"),
        ],
        vec![("order_type", "0"), ("time_in_force", "0")],
    ] {
        let mut extra = extra;
        extra.push(("market_index", "1"));
        let info = sign(&client, "sign_create_order", &with(LIMIT_ORDER, &extra))
            .unwrap_or_else(|error| panic!("{extra:?}: {error}"));
        assert_eq!(info["OrderExpiry"], 0, "{extra:?}");
    }
    // Resting, trigger and TWAP orders default to the 28-day expiry.
    for extra in [
        vec![("order_type", "0"), ("time_in_force", "1")],
        vec![("order_type", "0"), ("time_in_force", "2")],
        vec![
            ("order_type", "2"),
            ("time_in_force", "0"),
            ("trigger_price", "1"),
        ],
        vec![("order_type", "6"), ("time_in_force", "1")],
    ] {
        let mut extra = extra;
        extra.push(("market_index", "1"));
        let info = sign(&client, "sign_create_order", &with(LIMIT_ORDER, &extra))
            .unwrap_or_else(|error| panic!("{extra:?}: {error}"));
        assert!(
            info["OrderExpiry"]
                .as_i64()
                .is_some_and(|value| value > 1_700_000_000_000),
            "{extra:?}"
        );
    }
}

#[test]
fn grouped_orders_sign_and_submit_one_transaction() {
    for grouping in [1, 2, 3] {
        let sl = serde_json::json!({"market_index":1,"client_order_index":11,"base_amount":if grouping==2 {1000} else {0},"price":240000,"is_ask":true,"order_type":2,"time_in_force":0,"reduce_only":true,"trigger_price":240000,"order_expiry":1900000000000_i64});
        let mut tp = sl.clone();
        tp["client_order_index"] = 12.into();
        tp["order_type"] = 4.into();
        tp["trigger_price"] = 260000.into();
        let parent = serde_json::json!({"market_index":1,"client_order_index":10,"base_amount":1000,"price":250000,"is_ask":false,"order_type":1,"time_in_force":0,"order_expiry":0});
        let orders = match grouping {
            1 => serde_json::json!([parent, sl]),
            2 => serde_json::json!([sl, tp]),
            _ => serde_json::json!([parent, sl, tp]),
        };
        let (base, server) = serve(vec!["{\"code\":200}"]);
        let client = signing_client(base);
        block_on(async move {
            client
                .private_request(
                    "create_grouped_orders",
                    vec![
                        ("grouping_type".into(), grouping.to_string()),
                        ("orders".into(), orders.to_string()),
                        ("nonce".into(), "5".into()),
                    ],
                )
                .await
        })
        .expect("grouped transaction");
        let records = server.join().unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].path, "/api/v1/sendTx");
        assert_eq!(records[0].form_value("tx_type").as_deref(), Some("28"));
        let tx: Value = serde_json::from_str(&records[0].form_value("tx_info").unwrap()).unwrap();
        assert_eq!(tx["GroupingType"], grouping);
        assert_eq!(tx["Nonce"], 5);
        assert!(tx["Sig"].is_string());
        assert_eq!(
            tx["Orders"].as_array().unwrap().len(),
            if grouping == 3 { 3 } else { 2 }
        );
    }
}

#[test]
fn grouped_orders_validate_relationships_before_nonce_lookup() {
    let valid = serde_json::json!({"market_index":1,"client_order_index":11,"base_amount":1000,"price":240000,"is_ask":true,"order_type":2,"time_in_force":0,"reduce_only":true,"trigger_price":240000,"order_expiry":1900000000000_i64});
    let mut second = valid.clone();
    second["client_order_index"] = 12.into();
    second["order_type"] = 4.into();
    let client = signing_client("http://127.0.0.1:9".into());
    for (field, value) in [
        ("client_order_index", 11.into()),
        ("market_index", 2.into()),
        ("reduce_only", false.into()),
        ("order_expiry", 1800000000000_i64.into()),
        ("order_type", 2.into()),
        ("is_ask", false.into()),
    ] {
        let mut bad = second.clone();
        bad[field] = value;
        let orders = serde_json::json!([valid, bad]);
        let error = block_on({
            let client = client.clone();
            async move {
                client
                    .sign_request(
                        "sign_create_grouped_orders",
                        vec![
                            ("grouping_type".into(), "2".into()),
                            ("orders".into(), orders.to_string()),
                        ],
                    )
                    .await
            }
        })
        .unwrap_err();
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{field}: {error}"
        );
    }
}

#[test]
fn account_config_transactions_have_correct_types_and_signed_fields() {
    for (method, params, tx_type, expected) in [
        (
            "update_account_config",
            vec![("account_trading_mode", "1"), ("nonce", "5")],
            41,
            json!({"AccountTradingMode":1}),
        ),
        (
            "update_account_asset_config",
            vec![
                ("asset_index", "62"),
                ("asset_margin_mode", "0"),
                ("nonce", "5"),
            ],
            42,
            json!({"AssetIndex":62,"AssetMarginMode":0}),
        ),
    ] {
        let (base, server) = serve(vec!["{\"code\":200}"]);
        let client = signing_client(base);
        let params = pairs(&params);
        block_on(async move { client.private_request(method, params).await }).expect(method);
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].form_value("tx_type"), Some(tx_type.to_string()));
        let tx: Value = serde_json::from_str(&requests[0].form_value("tx_info").unwrap()).unwrap();
        for (key, value) in expected.as_object().unwrap() {
            assert_eq!(&tx[key], value);
        }
        assert_eq!(tx["Nonce"], 5);
        assert!(tx["Sig"].as_str().is_some_and(|s| !s.is_empty()));
    }
}

#[test]
fn account_config_rejects_invalid_modes_before_nonce_lookup() {
    let client = signing_client("http://127.0.0.1:1".into());
    for (method, params) in [
        (
            "sign_update_account_config",
            vec![("account_trading_mode", "2")],
        ),
        (
            "sign_update_account_config",
            vec![("account_trading_mode", "-1")],
        ),
        (
            "sign_update_account_asset_config",
            vec![("asset_index", "0"), ("asset_margin_mode", "1")],
        ),
        (
            "sign_update_account_asset_config",
            vec![("asset_index", "63"), ("asset_margin_mode", "1")],
        ),
        (
            "sign_update_account_asset_config",
            vec![("asset_index", "1"), ("asset_margin_mode", "2")],
        ),
    ] {
        let error = sign(&client, method, &params).unwrap_err();
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{method}: {error}"
        );
    }
}

#[test]
fn additional_account_and_deposit_routes_preserve_form_and_authorization() {
    #[allow(clippy::type_complexity)]
    let cases: &[(&str, bool, &str, &str, &[(&str, &str)])] = &[
        (
            "set_maker_only_api_keys",
            false,
            "POST",
            "/api/v1/setMakerOnlyApiKeys",
            &[
                ("account_index", "12"),
                ("api_key_indexes", "[]"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "change_account_tier",
            false,
            "POST",
            "/api/v1/changeAccountTier",
            &[
                ("account_index", "12"),
                ("new_tier", "premium"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "create_read_only_token",
            false,
            "POST",
            "/api/v1/tokens/create",
            &[
                ("name", "reporting"),
                ("account_index", "12"),
                ("expiry", "1800000000"),
                ("sub_account_access", "false"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "revoke_read_only_token",
            false,
            "POST",
            "/api/v1/tokens/revoke",
            &[
                ("token_id", "1"),
                ("account_index", "12"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "get_transaction",
            true,
            "GET",
            "/api/v1/tx",
            &[("by", "hash"), ("value", "abc")],
        ),
        (
            "get_transaction_by_l1_hash",
            true,
            "GET",
            "/api/v1/txFromL1TxHash",
            &[(
                "hash",
                "0x1111111111111111111111111111111111111111111111111111111111111111",
            )],
        ),
        (
            "set_account_metadata",
            false,
            "POST",
            "/api/v1/setAccountMetadata",
            &[
                ("master_account_index", "12"),
                ("target_account_index", "13"),
                ("api_key_index", "3"),
                ("metadata", r#"{"name":"bot","description":"market maker"}"#),
                ("authorization", "test-token"),
            ],
        ),
        (
            "acknowledge_notification",
            false,
            "POST",
            "/api/v1/notification/ack",
            &[
                ("notif_id", "notification-1"),
                ("account_index", "12"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "create_deposit_intent_address",
            true,
            "POST",
            "/api/v1/createIntentAddress",
            &[
                ("chain_id", "42161"),
                ("from_addr", "0x2222222222222222222222222222222222222222"),
                ("amount", "1"),
            ],
        ),
        (
            "get_latest_deposit",
            true,
            "GET",
            "/api/v1/deposit/latest",
            &[("l1_address", "0x2222222222222222222222222222222222222222")],
        ),
    ];
    for (name, public, method, path, params) in cases {
        let (url, server) = serve(vec!["{\"code\":200}"]);
        let client = account_client(url);
        block_on(async move {
            if *public {
                client.public_request(name, pairs(params)).await
            } else {
                client.private_request(name, pairs(params)).await
            }
        })
        .expect(name);
        let request = server.join().expect("server").pop().expect("request");
        assert_eq!(request.method, *method);
        assert_eq!(request.path, *path);
        let actual = if *method == "POST" {
            request.form()
        } else {
            request.query.clone()
        };
        let expected: Vec<_> = params
            .iter()
            .filter(|(k, _)| *k != "authorization")
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect();
        assert_eq!(actual, expected);
        assert_eq!(
            request.headers.get("authorization").map(String::as_str),
            if *public { None } else { Some(TOKEN) }
        );
    }
}

#[test]
fn api_key_restrictions_send_the_signed_strings_without_an_auth_token() {
    let signature = format!("0x{}1b", "11".repeat(64));
    let key = format!("0x{}", "AB".repeat(40));
    let params = [
        ("api_key_index", "3"),
        ("public_key", key.as_str()),
        ("market_ids", "[0, 1]"),
        (
            "series",
            r#"[{"creator_account_index":3,"tag":"btc-updown-5m"}]"#,
        ),
        ("allowed_ips", r#"["203.0.113.7"]"#),
        ("valid_until", "0"),
        ("timestamp", "1700000000"),
        ("signature", signature.as_str()),
    ];
    let (url, server) = serve(vec!["{\"code\":200}"]);
    let client = account_client(url);
    let owned_params = pairs(&params);
    block_on(async move {
        client
            .private_request("set_api_key_restrictions", owned_params)
            .await
    })
    .expect("restrictions");
    let request = server.join().expect("server").pop().expect("request");
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/api/v1/setApiKeyRestrictions");
    assert!(!request.headers.contains_key("authorization"));
    let form = request.form();
    let field = |name: &str| {
        form.iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
    };
    assert_eq!(field("account_index").as_deref(), Some("12"));
    assert_eq!(field("public_key"), Some("ab".repeat(40)));
    // The lists are signed byte for byte, so they are sent exactly as given.
    assert_eq!(field("market_ids").as_deref(), Some("[0, 1]"));
    assert_eq!(field("signature"), Some(signature.clone()));

    let far = (std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        + 181 * 86_400)
        .to_string();
    let base = |replace: (&'static str, String)| {
        params
            .iter()
            .map(|(key, value)| {
                if *key == replace.0 {
                    ((*key).to_string(), replace.1.clone())
                } else {
                    ((*key).to_string(), (*value).to_string())
                }
            })
            .collect::<Vec<_>>()
    };
    for bad in [
        ("allowed_ips", r#"["203.0.113.0/24"]"#.to_string()),
        ("market_ids", "[0,1".to_string()),
        ("valid_until", far),
        ("signature", "11".repeat(65)),
        ("public_key", "0xabc".to_string()),
        ("api_key_index", "255".to_string()),
    ] {
        let client = account_client("http://127.0.0.1:9".to_string());
        let name = bad.0;
        let request = base(bad);
        let error = block_on(async move {
            client
                .private_request("set_api_key_restrictions", request)
                .await
        })
        .expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
}

#[test]
fn partner_stats_v2_counts_distinct_accounts() {
    let client = public_client("http://127.0.0.1:9".to_string());
    let too_many = (1..=101)
        .map(|i| i.to_string())
        .collect::<Vec<_>>()
        .join(",");
    let error = block_on(async move {
        client
            .public_request(
                "get_partner_stats_v2",
                pairs(&[("account_indexes", too_many.as_str())]),
            )
            .await
    })
    .expect_err("101 accounts");
    assert!(error.to_string().contains("up to 100"), "{error}");
    let repeated = vec!["7"; 150].join(",");
    let recorded = record_public(
        "get_partner_stats_v2",
        &[("account_indexes", repeated.as_str())],
    );
    assert_eq!(recorded.path, "/api/v2/partnerStats");
}

#[test]
fn round_six_reads_reject_documented_misuse_before_sending() {
    let client = public_client("http://127.0.0.1:9".to_string());
    #[allow(clippy::type_complexity)]
    let public: &[(&str, &[(&str, &str)])] = &[
        (
            "get_binary_options_events",
            &[("event_ids", "1"), ("market_ids", "2")],
        ),
        ("get_binary_options_events", &[("event_ids", "0")]),
        ("get_binary_options_events", &[("limit", "101")]),
        ("get_fee_tiers", &[("filter", "options")]),
        (
            "get_up_down_candles",
            &[
                ("symbol", "btc"),
                ("duration", "5m"),
                ("start_timestamp", "1700003600"),
                ("end_timestamp", "1700000000"),
            ],
        ),
        ("get_points_leaderboard", &[("type", "monthly")]),
        ("get_partner_stats_v2", &[("period", "7d")]),
        ("get_partner_stats_v2", &[("account_indexes", "1,x")]),
        (
            "get_partner_stats_v2",
            &[("account_indexes", "1"), ("period", "1d")],
        ),
        (
            "get_partner_stats_v2",
            &[
                ("account_indexes", "1"),
                ("period", "7d"),
                ("start_timestamp", "1000"),
            ],
        ),
        (
            "get_partner_stats_v2",
            &[
                ("account_indexes", "1"),
                ("start_timestamp", "2000"),
                ("end_timestamp", "1000"),
            ],
        ),
    ];
    for (name, params) in public {
        let client = client.clone();
        let params = pairs(params);
        let error =
            block_on(async move { client.public_request(name, params).await }).expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
    let client = account_client("http://127.0.0.1:9".to_string());
    let error = block_on(async move {
        client
            .private_request(
                "set_account_metadata",
                pairs(&[
                    ("master_account_index", "12"),
                    ("target_account_index", "13"),
                    ("api_key_index", "3"),
                    ("metadata", "[\"bot\"]"),
                    ("authorization", "test-token"),
                ]),
            )
            .await
    })
    .expect_err("metadata must be an object");
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{error}"
    );
}

#[test]
fn documented_filters_and_enum_values_reach_the_wire() {
    let has = |recorded: &Recorded, key: &str, value: &str| {
        recorded
            .query
            .iter()
            .chain(recorded.form().iter())
            .any(|(k, v)| k == key && v == value)
    };
    let trades = record_public(
        "get_trades",
        &[
            ("sort_by", "timestamp"),
            ("limit", "10"),
            ("market_type", "perp,bo"),
            ("integrator_account_index", "-1"),
            ("order_index_str", "18446744073709551615"),
        ],
    );
    assert_eq!(trades.path, "/api/v1/trades");
    assert!(has(&trades, "market_type", "perp,bo"));
    assert!(has(&trades, "integrator_account_index", "-1"));
    assert!(has(&trades, "order_index_str", "18446744073709551615"));
    let candles = record_public(
        "get_candles",
        &[
            ("market_id", "1"),
            ("resolution", "1h"),
            ("start_timestamp", "1000"),
            ("end_timestamp", "2000"),
            ("count_back", "5"),
            ("merge_mark_price", "true"),
        ],
    );
    assert!(has(&candles, "merge_mark_price", "true"));
    let mark = record_public(
        "get_mark_price_candles",
        &[
            ("market_id", "1"),
            ("resolution", "1h"),
            ("start_timestamp", "1000"),
            ("end_timestamp", "2000"),
            ("count_back", "5"),
            ("connect_opens", "true"),
        ],
    );
    assert!(has(&mark, "connect_opens", "true"));
    let book = record_public(
        "get_order_book_orders",
        &[
            ("market_id", "1"),
            ("limit", "10"),
            ("n_sig_figs", "5"),
            ("mantissa", "2"),
        ],
    );
    assert!(has(&book, "n_sig_figs", "5") && has(&book, "mantissa", "2"));
    // Every leaderboard filter is optional; streak is a documented sort.
    let leaderboard = record_public(
        "get_pnl_leaderboard",
        &[
            ("sort_by", "streak"),
            (
                "l1_addresses",
                "0x1111111111111111111111111111111111111111,0x2222222222222222222222222222222222222222",
            ),
            ("integrator_account_index", "7"),
        ],
    );
    assert_eq!(leaderboard.path, "/api/v1/pnlLeaderboard");
    assert!(has(&leaderboard, "sort_by", "streak"));
    assert!(has(&leaderboard, "integrator_account_index", "7"));
    assert!(!leaderboard.query.iter().any(|(k, _)| k == "time_window"));
    let metrics = record_public(
        "get_exchange_metrics",
        &[("period", "d"), ("kind", "attribution_maker_fee")],
    );
    assert!(has(&metrics, "kind", "attribution_maker_fee"));
    let ack = record_private(
        "acknowledge_notification",
        &[
            ("account_index", "12"),
            ("ack_all", "true"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(ack.path, "/api/v1/notification/ack");
    assert_eq!(ack.form_value("ack_all").as_deref(), Some("true"));
    assert_eq!(ack.form_value("notif_id"), None);
    let transfers = record_private(
        "get_transfer_history",
        &[
            ("type", "ReferralProgramPayout"),
            ("type", "L2CreateStakingPool"),
            ("authorization", TOKEN),
        ],
    );
    assert!(has(&transfers, "type", "ReferralProgramPayout"));
    // Explorer routes use their own origin.
    let (url, server) = serve(vec!["{\"code\":200}"]);
    let client = public_client("http://127.0.0.1:1".into())
        .with_explorer_base_url(url)
        .expect("explorer URL");
    let types = r#"["InternalLiquidateSpot","L2UpdateAssetConfig","L2UpdateAccountAssetConfig"]"#;
    let params = pairs(&[
        ("param", "1"),
        ("pub_data_type", types),
        ("limit", "1"),
        ("offset", "1"),
    ]);
    block_on(async move {
        client
            .public_request("get_explorer_account_logs", params)
            .await
    })
    .expect("explorer logs");
    let logs = server.join().expect("server").pop().expect("request");
    // limit and offset are optional; the explorer defaults them.
    let (url, server) = serve(vec!["{\"code\":200}"]);
    let client = public_client("http://127.0.0.1:1".into())
        .with_explorer_base_url(url)
        .expect("explorer URL");
    block_on(async move {
        client
            .public_request("get_explorer_account_logs", pairs(&[("param", "1")]))
            .await
    })
    .expect("explorer logs without paging");
    let unpaged = server.join().expect("server").pop().expect("request");
    assert_eq!(unpaged.path, "/accounts/1/logs");
    assert!(unpaged.query.is_empty(), "{:?}", unpaged.query);
    assert!(has(&logs, "pub_data_type", "L2UpdateAccountAssetConfig"));

    let client = public_client("http://127.0.0.1:9".to_string());
    let too_many = vec!["0x1111111111111111111111111111111111111111"; 151].join(",");
    let rejected: Vec<(&str, Vec<(&str, &str)>)> = vec![
        // The mantissa needs n_sig_figs 5 or 6; n_sig_figs is 2..6.
        (
            "get_order_book_orders",
            vec![("market_id", "1"), ("limit", "10"), ("mantissa", "2")],
        ),
        (
            "get_order_book_orders",
            vec![
                ("market_id", "1"),
                ("limit", "10"),
                ("n_sig_figs", "4"),
                ("mantissa", "2"),
            ],
        ),
        (
            "get_order_book_orders",
            vec![("market_id", "1"), ("limit", "10"), ("n_sig_figs", "7")],
        ),
        // trades spells the perpetual type `perp`.
        (
            "get_trades",
            vec![
                ("sort_by", "timestamp"),
                ("limit", "10"),
                ("market_type", "perps"),
            ],
        ),
        (
            "get_pnl_leaderboard",
            vec![("l1_addresses", too_many.as_str())],
        ),
    ];
    for (name, params) in rejected {
        let client = client.clone();
        let params = pairs(&params);
        let error =
            block_on(async move { client.public_request(name, params).await }).expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
}

#[test]
fn aggregated_trades_order_fills_and_volume_quota_follow_the_api_reference() {
    let aggregated = record_public(
        "get_aggregated_trades",
        &[
            ("account_index", "12"),
            ("market_type", "perps,spot"),
            ("type", "market_settlement"),
            ("role", "maker"),
            ("ask_filter", "-1"),
            ("start_timestamp", "1737072000000"),
            ("end_timestamp", "1737072000001"),
            ("limit", "1000"),
        ],
    );
    assert_eq!(
        (aggregated.method.as_str(), aggregated.path.as_str()),
        ("GET", "/api/v1/aggregatedTrades")
    );
    assert!(!aggregated.headers.contains_key("authorization"));
    assert!(
        aggregated
            .query
            .contains(&("market_type".into(), "perps,spot".into()))
    );
    let fills = record_private(
        "get_account_order_fills",
        &[
            ("market_id", "1"),
            ("between_timestamps", "1792627200-1792713600"),
            ("limit", "1000"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(
        (fills.method.as_str(), fills.path.as_str()),
        ("GET", "/api/v1/accountOrderFills")
    );
    assert_eq!(
        fills.headers.get("authorization").map(String::as_str),
        Some(TOKEN)
    );
    assert!(fills.query.contains(&("account_index".into(), "12".into())));
    // 1,000,000 quota costs 500 USDC = 500,000,000 base units.
    let tx_info = r#"{"ToAccountIndex":765210,"AssetIndex":3,"Amount":500000000,"Sig":"fixture"}"#;
    let quota = record_private(
        "buy_volume_quota",
        &[
            ("quota", "1000000"),
            ("tx_info", tx_info),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(
        (quota.method.as_str(), quota.path.as_str()),
        ("POST", "/api/v1/buyVolumeQuota")
    );
    assert_eq!(quota.form_value("quota").as_deref(), Some("1000000"));
    assert_eq!(quota.form_value("tx_info").as_deref(), Some(tx_info));
    let claim = record_private(
        "buy_volume_quota",
        &[
            ("quota", "1000000"),
            ("tx_hash", "0xabc"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(claim.form_value("tx_hash").as_deref(), Some("0xabc"));
    assert_eq!(claim.form_value("tx_info"), None);

    let client = public_client("http://127.0.0.1:9".to_string());
    let public: &[&[(&str, &str)]] = &[
        &[("market_type", "perps")],
        &[("account_index", "12"), ("market_type", "perp")],
        &[("account_index", "12"), ("type", "market-settlement")],
        &[("account_index", "12"), ("role", "all")],
        &[("account_index", "12"), ("ask_filter", "2")],
        &[
            ("account_index", "12"),
            ("start_timestamp", "1737071999999"),
        ],
        &[
            ("account_index", "12"),
            ("start_timestamp", "1737072000000"),
            ("end_timestamp", "1737072000000"),
        ],
        &[("account_index", "12"), ("limit", "1001")],
        &[("account_index", "12"), ("order_index_str", "0")],
    ];
    for params in public {
        let client = client.clone();
        let params = pairs(params);
        let error = block_on(async move {
            client
                .public_request("get_aggregated_trades", params.clone())
                .await
        })
        .expect_err("aggregatedTrades misuse");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
    let client = account_client("http://127.0.0.1:9".to_string());
    let paid = |amount: &str, asset: &str| {
        format!(r#"{{"AssetIndex":{asset},"Amount":{amount},"Sig":"fixture"}}"#)
    };
    let wrong_amount = paid("500", "3");
    let wrong_asset = paid("500000000", "1");
    let private: Vec<(&str, Vec<(&str, &str)>)> = vec![
        (
            "get_account_order_fills",
            vec![
                ("market_id", "1"),
                ("between_timestamps", "1792713600-1792627200"),
                ("limit", "10"),
            ],
        ),
        (
            "get_account_order_fills",
            vec![
                ("market_id", "1"),
                ("between_timestamps", "1792627200"),
                ("limit", "10"),
            ],
        ),
        (
            "get_account_order_fills",
            vec![
                ("market_id", "1"),
                ("between_timestamps", "1792627200-1792713600"),
                ("limit", "1001"),
            ],
        ),
        (
            "get_account_order_fills",
            vec![
                ("between_timestamps", "1792627200-1792713600"),
                ("limit", "10"),
            ],
        ),
        (
            "buy_volume_quota",
            vec![
                ("quota", "1000000"),
                ("tx_info", tx_info),
                ("tx_hash", "0xabc"),
            ],
        ),
        ("buy_volume_quota", vec![("quota", "1000000")]),
        (
            "buy_volume_quota",
            vec![("quota", "15000001"), ("tx_hash", "0xabc")],
        ),
        (
            "buy_volume_quota",
            vec![("quota", "1000000"), ("tx_info", wrong_amount.as_str())],
        ),
        (
            "buy_volume_quota",
            vec![("quota", "1000000"), ("tx_info", wrong_asset.as_str())],
        ),
        (
            "buy_volume_quota",
            vec![("quota", "1000000"), ("tx_info", r#"{"Amount":500000000}"#)],
        ),
    ];
    for (name, params) in private {
        let client = client.clone();
        let mut params = pairs(&params);
        params.push(("authorization".into(), TOKEN.into()));
        let error =
            block_on(async move { client.private_request(name, params).await }).expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
}

#[test]
fn binary_options_operator_events_follow_the_deployer_guide() {
    let metadata = r#"{"type":"binary","outcomes":[{"market_id":7390,"label":"Cut"}]}"#;
    let create = record_private(
        "create_binary_options_event",
        &[
            ("account_index", "12"),
            ("title", "Will the Fed cut rates in December 2026?"),
            ("tag", "acme-fed"),
            ("event_kind", "one_off"),
            ("start_at", "1796774400000"),
            ("end_at", "1796860800000"),
            ("metadata", metadata),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(
        (create.method.as_str(), create.path.as_str()),
        ("POST", "/api/v1/event/create")
    );
    assert_eq!(
        create.headers.get("authorization").map(String::as_str),
        Some(TOKEN)
    );
    assert_eq!(create.form_value("metadata").as_deref(), Some(metadata));
    assert_eq!(create.form_value("authorization"), None);
    let update = record_private(
        "update_binary_options_event",
        &[
            ("event_id", "3301"),
            ("account_index", "12"),
            ("title", "BTC up or down"),
            ("tag", "acme-btc"),
            ("event_kind", "recurrent"),
            ("recurrence_period_seconds", "900"),
            ("start_at", "1796774400000"),
            ("end_at", "1796775300000"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(update.path, "/api/v1/event/update");
    assert_eq!(update.form_value("event_id").as_deref(), Some("3301"));
    assert_eq!(
        update.form_value("recurrence_period_seconds").as_deref(),
        Some("900")
    );
    let register = record_private(
        "register_binary_options_event_order_book",
        &[
            ("account_index", "12"),
            ("event_id", "3301"),
            ("market_index", "7390"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(register.path, "/api/v1/event/registerOrderBook");
    assert_eq!(register.form_value("market_index").as_deref(), Some("7390"));

    let client = account_client("http://127.0.0.1:9".to_string());
    let long_title = "x".repeat(101);
    let long_description = "x".repeat(501);
    let large_metadata = format!(r#"{{"a":"{}"}}"#, "x".repeat(16 * 1024));
    let bad: Vec<Vec<(&str, &str)>> = vec![
        vec![("title", long_title.as_str())],
        vec![("description", long_description.as_str())],
        vec![("event_kind", "weekly")],
        // A recurrent event needs a tag and a positive period; a one-off takes period 0.
        vec![
            ("event_kind", "recurrent"),
            ("recurrence_period_seconds", "900"),
        ],
        vec![("event_kind", "recurrent"), ("tag", "acme-btc")],
        vec![("recurrence_period_seconds", "900")],
        vec![("end_at", "1000")],
        vec![("metadata", "[]")],
        vec![("metadata", large_metadata.as_str())],
    ];
    for overrides in bad {
        let mut params = vec![
            ("account_index", "12"),
            ("title", "t"),
            ("start_at", "1000"),
            ("end_at", "2000"),
            ("authorization", TOKEN),
        ];
        for (key, value) in &overrides {
            params.retain(|(existing, _)| existing != key);
            params.push((key, value));
        }
        let client = client.clone();
        let params = pairs(&params);
        let error = block_on(async move {
            client
                .private_request("create_binary_options_event", params)
                .await
        })
        .expect_err("event misuse");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{overrides:?}: {error}"
        );
    }
}

#[test]
fn notification_history_and_operator_markets_follow_the_api_reference() {
    let history = record_private(
        "get_notification_history",
        &[
            ("kind", "liquidation,cash_flow"),
            ("limit", "100"),
            ("authorization", TOKEN),
        ],
    );
    assert_eq!(
        (history.method.as_str(), history.path.as_str()),
        ("GET", "/api/v1/notification/history")
    );
    assert!(
        history
            .query
            .contains(&("account_index".into(), "12".into()))
    );
    assert!(
        history
            .query
            .contains(&("kind".into(), "liquidation,cash_flow".into()))
    );
    assert_eq!(
        history.headers.get("authorization").map(String::as_str),
        Some(TOKEN)
    );
    let slots = record_public(
        "get_binary_options_operator_markets",
        &[
            ("operator_account_index", "12"),
            ("cursor", "1200"),
            ("limit", "200"),
        ],
    );
    assert_eq!(slots.path, "/api/v1/operatorMarkets");
    assert!(slots.query.contains(&("limit".into(), "200".into())));

    let client = account_client("http://127.0.0.1:9".to_string());
    for params in [
        vec![("kind", "funding"), ("authorization", TOKEN)],
        vec![("limit", "101"), ("authorization", TOKEN)],
    ] {
        let client = client.clone();
        let params = pairs(&params);
        let error = block_on(async move {
            client
                .private_request("get_notification_history", params)
                .await
        })
        .expect_err("notification history misuse");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
    let client = public_client("http://127.0.0.1:9".to_string());
    for params in [
        vec![("operator_account_index", "12"), ("limit", "201")],
        vec![("limit", "10")],
    ] {
        let client = client.clone();
        let params = pairs(&params);
        let error = block_on(async move {
            client
                .public_request("get_binary_options_operator_markets", params)
                .await
        })
        .expect_err("operator markets misuse");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{error}"
        );
    }
}

#[test]
fn pool_transactions_have_official_types_and_fields() {
    for (method, params, tx_type, expected) in [
        (
            "create_public_pool",
            vec![
                ("operator_fee", "1"),
                ("initial_total_shares", "1"),
                ("min_operator_share_rate", "1"),
                ("nonce", "5"),
            ],
            10,
            json!({"OperatorFee": 1, "InitialTotalShares": 1, "MinOperatorShareRate": 1}),
        ),
        (
            "update_public_pool",
            vec![
                ("public_pool_index", "1"),
                ("status", "1"),
                ("operator_fee", "1"),
                ("min_operator_share_rate", "1"),
                ("nonce", "5"),
            ],
            11,
            json!({"PublicPoolIndex": 1, "Status": 1, "OperatorFee": 1, "MinOperatorShareRate": 1}),
        ),
        (
            "mint_shares",
            vec![
                ("public_pool_index", "140737488355328"),
                ("share_amount", "1"),
                ("nonce", "5"),
            ],
            18,
            json!({"PublicPoolIndex": 140737488355328_u64, "ShareAmount": 1}),
        ),
        (
            "burn_shares",
            vec![
                ("public_pool_index", "140737488355328"),
                ("share_amount", "1"),
                ("nonce", "5"),
            ],
            19,
            json!({"PublicPoolIndex": 140737488355328_u64, "ShareAmount": 1}),
        ),
        (
            "stake_assets",
            vec![
                ("staking_pool_index", "140737488355328"),
                ("share_amount", "1"),
                ("nonce", "5"),
            ],
            35,
            json!({"StakingPoolIndex": 140737488355328_u64, "ShareAmount": 1}),
        ),
        (
            "unstake_assets",
            vec![
                ("staking_pool_index", "140737488355328"),
                ("share_amount", "1"),
                ("nonce", "5"),
            ],
            36,
            json!({"StakingPoolIndex": 140737488355328_u64, "ShareAmount": 1}),
        ),
    ] {
        let (base, server) = serve(vec!["{\"code\":200}"]);
        let client = signing_client(base);
        let params = pairs(&params);
        block_on(async move { client.private_request(method, params).await }).expect(method);
        let requests = server.join().unwrap();
        assert_eq!(requests.len(), 1);
        assert_eq!(requests[0].form_value("tx_type"), Some(tx_type.to_string()));
        let tx: Value = serde_json::from_str(&requests[0].form_value("tx_info").unwrap()).unwrap();
        for (key, value) in expected.as_object().unwrap() {
            assert_eq!(&tx[key], value);
        }
        assert_eq!(tx["Nonce"], 5);
        assert!(tx["Sig"].as_str().is_some_and(|s| !s.is_empty()));
    }
}

#[test]
fn explorer_uses_separate_origin_and_official_paths() {
    for (name, private, path, params) in [
        (
            "get_pnl_leaderboard",
            false,
            "/api/v1/pnlLeaderboard",
            vec![
                ("time_window", "24h"),
                ("sort_by", "pnl"),
                ("sort_dir", "asc"),
                ("limit", "10"),
                ("offset", "0"),
            ],
        ),
        (
            "export_historical_trades",
            true,
            "/api/v1/export/historicalTrades",
            vec![
                ("l1_address", "0x1111111111111111111111111111111111111111"),
                ("date", "2026-09-01"),
                ("authorization", "test-token"),
            ],
        ),
        (
            "get_explorer_account_logs",
            false,
            "/accounts/1/logs",
            vec![("param", "1"), ("limit", "1"), ("offset", "1")],
        ),
        (
            "get_explorer_account_positions",
            false,
            "/accounts/1/positions",
            vec![("param", "1")],
        ),
        (
            "get_explorer_account_assets",
            false,
            "/accounts/1/assets",
            vec![("param", "1")],
        ),
        ("get_explorer_batches", false, "/batches", vec![]),
        (
            "get_explorer_batch",
            false,
            "/batches/1",
            vec![("batchId", "1")],
        ),
        ("get_explorer_blocks", false, "/blocks", vec![]),
        (
            "get_explorer_block",
            false,
            "/blocks/1",
            vec![("blockId", "1")],
        ),
        ("get_explorer_log", false, "/logs/1", vec![("hash", "1")]),
        ("get_explorer_markets", false, "/markets", vec![]),
        (
            "get_explorer_market_logs",
            false,
            "/markets/1/logs",
            vec![("symbol", "1")],
        ),
        ("search_explorer", false, "/search", vec![("q", "1")]),
        (
            "get_explorer_transaction_stats",
            false,
            "/stats/tx",
            vec![("aggregation_period", "1")],
        ),
        ("get_explorer_total", false, "/total", vec![]),
    ] {
        let (url, server) = serve(vec!["{\"code\":200}"]);
        let client = account_client(if name.contains("explorer") {
            "http://127.0.0.1:1".into()
        } else {
            url.clone()
        })
        .with_explorer_base_url(url)
        .expect("explorer URL");
        block_on(async move {
            if private {
                client.private_request(name, pairs(&params)).await
            } else {
                client.public_request(name, pairs(&params)).await
            }
        })
        .expect(name);
        let request = server.join().expect("server").pop().expect("request");
        assert_eq!(request.path, path);
        assert_eq!(request.method, "GET");
        assert!(!request.query.iter().any(|(key, _)| matches!(
            key.as_str(),
            "authorization" | "param" | "batchId" | "blockId" | "hash" | "symbol"
        )));
    }
}

#[test]
fn same_master_transfer_has_no_external_wallet_signature() {
    let client = signing_client("http://127.0.0.1:1".into());
    let tx = block_on(async move {
        client
            .sign_transfer_l2_account(pairs(&[
                ("to_account_index", "13"),
                ("asset_index", "3"),
                ("from_route_type", "0"),
                ("to_route_type", "1"),
                ("amount", "4294967297"),
                ("nonce", "5"),
            ]))
            .await
    })
    .expect("sign");
    assert_eq!(tx.tx_type, 12);
    let info: Value = serde_json::from_str(&tx.tx_info).expect("JSON");
    assert_eq!(info["FromAccountIndex"], 12);
    assert_eq!(info["ToAccountIndex"], 13);
    assert_eq!(info["L1Sig"], "");
    assert_eq!(info["Memo"], json!([0; 32].to_vec()));
    assert_eq!(info["Amount"], 4294967297_u64);
}

#[tokio::test]
async fn every_typed_wrapper_reaches_dispatch() {
    // The typed Rust methods must reach the same dispatch Python calls by name.
    let url = crate::exchanges::wrapper_dispatch::instant_server();
    let client = signing_client(url.clone());
    crate::exchanges::wrapper_dispatch::assert_dispatch(
        "lighter",
        "LighterClient",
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
async fn every_typed_sign_wrapper_reaches_sign_dispatch() {
    // Each typed `sign_*` method must name a signing route the dispatch knows; empty
    // parameters are rejected by validation, never as an unknown sign method.
    let client = signing_client(crate::exchanges::wrapper_dispatch::instant_server());
    let calls: Vec<(
        &str,
        crate::Result<crate::exchanges::lighter::LighterSignedTransaction>,
    )> = vec![
        (
            "sign_update_account_config",
            client.sign_update_account_config(vec![]).await,
        ),
        (
            "sign_update_account_asset_config",
            client.sign_update_account_asset_config(vec![]).await,
        ),
        (
            "sign_create_grouped_orders",
            client.sign_create_grouped_orders(vec![]).await,
        ),
        ("sign_create_order", client.sign_create_order(vec![]).await),
        ("sign_cancel_order", client.sign_cancel_order(vec![]).await),
        ("sign_modify_order", client.sign_modify_order(vec![]).await),
        (
            "sign_cancel_all_orders",
            client.sign_cancel_all_orders(vec![]).await,
        ),
        (
            "sign_update_leverage",
            client.sign_update_leverage(vec![]).await,
        ),
        (
            "sign_update_margin",
            client.sign_update_margin(vec![]).await,
        ),
        (
            "sign_create_sub_account",
            client.sign_create_sub_account(vec![]).await,
        ),
        (
            "sign_change_api_key_signed",
            client.sign_change_api_key_signed(vec![]).await,
        ),
        (
            "sign_create_public_pool",
            client.sign_create_public_pool(vec![]).await,
        ),
        (
            "sign_update_public_pool",
            client.sign_update_public_pool(vec![]).await,
        ),
        ("sign_mint_shares", client.sign_mint_shares(vec![]).await),
        ("sign_burn_shares", client.sign_burn_shares(vec![]).await),
        ("sign_stake_assets", client.sign_stake_assets(vec![]).await),
        (
            "sign_unstake_assets",
            client.sign_unstake_assets(vec![]).await,
        ),
        (
            "sign_transfer_l2_account",
            client.sign_transfer_l2_account(vec![]).await,
        ),
        ("sign_withdraw_l2", client.sign_withdraw_l2(vec![]).await),
        (
            "sign_approve_integrator",
            client.sign_approve_integrator(vec![]).await,
        ),
    ];
    let source = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/exchanges/lighter/wrappers.rs"),
    )
    .expect("wrappers source");
    let mut declared: Vec<&str> = source
        .split("pub async fn ")
        .skip(1)
        .map(|chunk| &chunk[..chunk.find('(').expect("signature")])
        .collect();
    let mut called: Vec<&str> = calls.iter().map(|(name, _)| *name).collect();
    declared.sort_unstable();
    called.sort_unstable();
    assert_eq!(called, declared, "typed sign wrapper list is stale");
    for (name, result) in calls {
        let error = result.expect_err(name).to_string();
        assert!(
            !error.contains("unsupported Lighter sign method"),
            "{name}: {error}"
        );
    }
}

#[test]
fn transactions_on_one_api_key_take_turns_with_the_next_nonce() {
    // Either body answers both endpoints: a nonce for nextNonce, code 200 for sendTx.
    let body = "{\"code\":200,\"nonce\":\"77\"}";
    let (base_url, server) = serve(vec![body; 4]);
    let client = signing_client(base_url);
    block_on(async move {
        let cancel = || {
            client.private_request(
                "cancel_order",
                pairs(&[("market_index", "1"), ("order_index", "5")]),
            )
        };
        tokio::try_join!(cancel(), cancel())
    })
    .expect("cancels");
    let paths: Vec<String> = server
        .join()
        .expect("server")
        .into_iter()
        .map(|recorded| recorded.path)
        .collect();
    // The second transaction fetches its nonce only after the first one was sent.
    assert_eq!(
        paths,
        [
            "/api/v1/nextNonce",
            "/api/v1/sendTx",
            "/api/v1/nextNonce",
            "/api/v1/sendTx"
        ]
    );
}
