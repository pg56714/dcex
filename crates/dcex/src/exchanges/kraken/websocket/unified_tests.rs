//! Unified WebSocket derivatives frames, token handling and local rejection, against local
//! peers only.

use std::time::Duration;

use base64::Engine;
use serde_json::{Value, json};

use super::unified::{PRIVATE_URL, PUBLIC_URL};
use super::{KrakenUnifiedPrivateWebSocket, KrakenUnifiedPublicWebSocket};
use crate::product_table::{MarketInfo, ProductTable};
use crate::ws::test_peer::{TestPeer, http_sequence};

const UUID: &str = "6d1b345e-2821-40e2-ad83-4ecb18a06876";

async fn public() -> (KrakenUnifiedPublicWebSocket, TestPeer) {
    let peer = TestPeer::start().await;
    let mut ws =
        KrakenUnifiedPublicWebSocket::with_url(peer.url.clone(), Duration::from_secs(5)).unwrap();
    ws.connect().await.unwrap();
    (ws, peer)
}

async fn private() -> (KrakenUnifiedPrivateWebSocket, TestPeer) {
    let peer = TestPeer::start().await;
    let body = json!({"error": [], "result": {"token": "ws-token", "expires": 900}});
    let (http, calls) = http_sequence(vec![body.to_string()]);
    let secret = base64::engine::general_purpose::STANDARD.encode([7u8; 64]);
    let mut ws = KrakenUnifiedPrivateWebSocket::with_urls(
        "api-key".into(),
        secret,
        Duration::from_secs(5),
        http,
        peer.url.clone(),
    )
    .unwrap();
    assert_eq!(ws.connect().await.unwrap(), "ws-token");
    assert_eq!(ws.token(), Some("ws-token"));
    let calls = calls.join().unwrap();
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].target, "/0/private/GetWebSocketsToken");
    assert_eq!(calls[0].header("API-Key"), Some("api-key"));
    assert!(calls[0].header("API-Sign").is_some());
    (ws, peer)
}

fn symbols(values: &[&str]) -> Vec<String> {
    values.iter().map(ToString::to_string).collect()
}

fn swap_row(product: &str, native: &str, kind: &str) -> MarketInfo {
    MarketInfo {
        exchange: "kraken".into(),
        product_symbol: product.into(),
        exchange_symbol: native.into(),
        product_type: kind.into(),
        exchange_type: "flexible_futures".into(),
        ..MarketInfo::default()
    }
}

#[tokio::test]
async fn market_channels_send_documented_derivatives_parameters() {
    let (mut ws, mut peer) = public().await;
    let pair = symbols(&["BTC-USD-SWAP", "PF_ETHUSD"]);
    ws.subscribe_ticker(pair.clone(), true).await.unwrap();
    ws.unsubscribe_ticker(pair.clone()).await.unwrap();
    ws.subscribe_orderbook(pair.clone(), 25, false)
        .await
        .unwrap();
    ws.unsubscribe_orderbook(pair.clone(), 25).await.unwrap();
    ws.subscribe_trades(pair.clone(), true).await.unwrap();
    ws.unsubscribe_trades(pair.clone()).await.unwrap();
    ws.subscribe_klines(pair.clone(), 5, "mark", true)
        .await
        .unwrap();
    ws.unsubscribe_klines(pair.clone(), 5).await.unwrap();
    ws.subscribe_instruments(false).await.unwrap();
    ws.unsubscribe_instruments().await.unwrap();
    ws.subscribe_rfqs(true).await.unwrap();
    let last = ws.unsubscribe_rfqs().await.unwrap();
    let native = json!(["PF_XBTUSD", "PF_ETHUSD"]);
    let market = |channel: &str| json!({"channel": channel, "asset_class": "derivatives", "symbol": native.clone()});
    let with = |mut params: Value, extra: Value| {
        for (key, value) in extra.as_object().unwrap() {
            params[key] = value.clone();
        }
        params
    };
    let expected = [
        (
            "subscribe",
            with(market("ticker"), json!({"snapshot": true})),
        ),
        ("unsubscribe", market("ticker")),
        (
            "subscribe",
            with(market("book"), json!({"depth": 25, "snapshot": false})),
        ),
        ("unsubscribe", with(market("book"), json!({"depth": 25}))),
        (
            "subscribe",
            with(market("trade"), json!({"snapshot": true})),
        ),
        ("unsubscribe", market("trade")),
        (
            "subscribe",
            with(
                market("ohlc"),
                json!({"interval": 5, "tick_type": "mark", "snapshot": true}),
            ),
        ),
        ("unsubscribe", with(market("ohlc"), json!({"interval": 5}))),
        (
            "subscribe",
            json!({"channel": "instrument", "asset_class": "derivatives", "snapshot": false}),
        ),
        (
            "unsubscribe",
            json!({"channel": "instrument", "asset_class": "derivatives"}),
        ),
        (
            "subscribe",
            json!({"channel": "rfqs", "asset_class": "derivatives", "snapshot": true}),
        ),
        (
            "unsubscribe",
            json!({"channel": "rfqs", "asset_class": "derivatives"}),
        ),
    ];
    for (index, (method, params)) in expected.into_iter().enumerate() {
        assert_eq!(
            peer.next_json().await,
            json!({"method": method, "params": params, "req_id": index + 1})
        );
    }
    assert_eq!(last, 12);
    let id = ws.ping().await.unwrap();
    assert_eq!(
        peer.next_json().await,
        json!({"method": "ping", "req_id": id})
    );
    peer.push_json(&json!({"channel": "heartbeat"}));
    assert_eq!(ws.recv().await.unwrap()["channel"], "heartbeat");
    peer.push("{}");
    assert_eq!(ws.recv_bytes().await.unwrap(), b"{}");
    ws.close().await.unwrap();
    assert!(!ws.is_connected());
}

#[tokio::test]
async fn invalid_market_requests_are_rejected_before_sending() {
    let (mut ws, mut peer) = public().await;
    let btc = symbols(&["PF_XBTUSD"]);
    assert!(ws.subscribe_orderbook(btc.clone(), 50, true).await.is_err());
    assert!(ws.unsubscribe_orderbook(btc.clone(), 15).await.is_err());
    assert!(
        ws.subscribe_klines(btc.clone(), 2, "trade", true)
            .await
            .is_err()
    );
    assert!(
        ws.subscribe_klines(btc.clone(), 1, "index", true)
            .await
            .is_err()
    );
    assert!(ws.subscribe_ticker(Vec::new(), true).await.is_err());
    for symbol in [
        "BTC/USD",
        "BTC-USD-SPOT",
        "XBTUSD",
        "OF_XBTUSD_260925_106000_C",
        " ",
    ] {
        let error = ws
            .subscribe_trades(symbols(&[symbol]), false)
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("Kraken Unified WebSocket"),
            "{error}"
        );
    }
    assert!(peer.quiet(Duration::from_millis(200)).await);
}

#[tokio::test]
async fn product_table_symbols_reach_the_frame() {
    let table = ProductTable::new(vec![
        swap_row("BTC-USD-SWAP", "PF_XBTUSD", "swap"),
        swap_row("BTC-USD-261225-FUTURES", "FF_XBTUSD_261225", "futures"),
    ]);
    let peer_symbols = |frame: Value| frame["params"]["symbol"].clone();
    let (ws, mut peer) = public().await;
    let mut ws = ws.with_product_table(table);
    ws.subscribe_trades(
        symbols(&["BTC-USD-SWAP", "BTC-USD-261225-FUTURES", "PF_XBTUSD"]),
        false,
    )
    .await
    .unwrap();
    assert_eq!(
        peer_symbols(peer.next_json().await),
        json!(["PF_XBTUSD", "FF_XBTUSD_261225", "PF_XBTUSD"])
    );
    let error = ws
        .subscribe_trades(symbols(&["NOT-LISTED"]), false)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("Cannot resolve"), "{error}");
    assert!(peer.quiet(Duration::from_millis(200)).await);
}

#[tokio::test]
async fn account_channels_carry_the_token_and_asset_class_only_where_documented() {
    let (mut ws, mut peer) = private().await;
    ws.subscribe_executions(true, false, Some(true), Some(false))
        .await
        .unwrap();
    ws.subscribe_executions(true, false, None, None)
        .await
        .unwrap();
    ws.subscribe_balances(false).await.unwrap();
    ws.subscribe_ledgers().await.unwrap();
    ws.subscribe_margin().await.unwrap();
    ws.subscribe_positions(None, true).await.unwrap();
    ws.subscribe_positions(Some(false), false).await.unwrap();
    ws.subscribe_positions(None, false).await.unwrap();
    ws.subscribe_preferences().await.unwrap();
    ws.subscribe_quotes(true).await.unwrap();
    ws.subscribe_level3(symbols(&["BTC-USD-SWAP"]), 100, true)
        .await
        .unwrap();
    let derivatives = |channel: &str, extra: Value| {
        let mut params =
            json!({"channel": channel, "asset_class": "derivatives", "token": "ws-token"});
        for (key, value) in extra.as_object().unwrap() {
            params[key] = value.clone();
        }
        params
    };
    for (index, params) in [
        derivatives(
            "executions",
            json!({"snap_orders": true, "snap_trades": false, "order_status": true, "ratecounter": false}),
        ),
        derivatives(
            "executions",
            json!({"snap_orders": true, "snap_trades": false}),
        ),
        json!({"channel": "balances", "token": "ws-token", "snapshot": false}),
        json!({"channel": "ledgers", "token": "ws-token"}),
        derivatives("margin", json!({})),
        derivatives("positions", json!({"with_margin": true})),
        derivatives("positions", json!({"snapshot": false})),
        derivatives("positions", json!({})),
        json!({"channel": "preferences", "token": "ws-token"}),
        derivatives("quotes", json!({"snapshot": true})),
        derivatives(
            "level3",
            json!({"symbol": ["PF_XBTUSD"], "depth": 100, "snapshot": true}),
        ),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            peer.next_json().await,
            json!({"method": "subscribe", "params": params, "req_id": index + 1})
        );
    }
    ws.unsubscribe_executions().await.unwrap();
    ws.unsubscribe_balances().await.unwrap();
    ws.unsubscribe_ledgers().await.unwrap();
    ws.unsubscribe_margin().await.unwrap();
    ws.unsubscribe_positions().await.unwrap();
    ws.unsubscribe_preferences().await.unwrap();
    ws.unsubscribe_quotes().await.unwrap();
    ws.unsubscribe_level3(symbols(&["PF_XBTUSD"]), 100)
        .await
        .unwrap();
    for params in [
        derivatives("executions", json!({})),
        json!({"channel": "balances", "token": "ws-token"}),
        json!({"channel": "ledgers", "token": "ws-token"}),
        derivatives("margin", json!({})),
        derivatives("positions", json!({})),
        json!({"channel": "preferences", "token": "ws-token"}),
        derivatives("quotes", json!({})),
        derivatives("level3", json!({"symbol": ["PF_XBTUSD"], "depth": 100})),
    ] {
        let frame = peer.next_json().await;
        assert_eq!(frame["method"], "unsubscribe");
        assert_eq!(frame["params"], params);
    }
    let id = ws.ping().await.unwrap();
    assert_eq!(
        peer.next_json().await,
        json!({"method": "ping", "req_id": id})
    );
    peer.push_json(&json!({"channel": "executions", "type": "update", "data": []}));
    assert_eq!(ws.recv().await.unwrap()["channel"], "executions");
    ws.close().await.unwrap();
    assert!(!ws.is_connected());
}

#[tokio::test]
async fn order_entry_carries_the_token_and_derivatives_asset_class() {
    let (mut ws, mut peer) = private().await;
    let order = json!({
        "order_type": "limit", "side": "buy", "order_qty": 1.2, "symbol": "BTC-USD-SWAP",
        "limit_price": 26500.4, "cl_ord_id": UUID,
    });
    let id = ws.add_order(order.clone()).await.unwrap();
    let frame = peer.next_json().await;
    let mut expected = order;
    expected["symbol"] = "PF_XBTUSD".into();
    expected["asset_class"] = "derivatives".into();
    expected["token"] = "ws-token".into();
    assert_eq!(
        frame,
        json!({"method": "add_order", "params": expected, "req_id": id})
    );

    ws.amend_order(json!({"cl_ord_id": UUID, "order_qty": 2}))
        .await
        .unwrap();
    ws.cancel_order(json!({"order_id": [UUID]})).await.unwrap();
    ws.batch_add(json!({
        "symbol": "PF_XBTUSD",
        "orders": [
            {"order_type": "limit", "side": "buy", "order_qty": 1, "limit_price": 100},
            {"order_type": "market", "side": "sell", "order_qty": 1},
        ],
    }))
    .await
    .unwrap();
    ws.batch_cancel(json!({"orders": [UUID], "cl_ord_id": ["client-1"]}))
        .await
        .unwrap();
    ws.cancel_all().await.unwrap();
    ws.cancel_after(60).await.unwrap();
    ws.set_leverage_preference("BTC-USD-SWAP", Some(5.0))
        .await
        .unwrap();
    ws.set_leverage_preference("PF_XBTUSD", None).await.unwrap();
    ws.trade_request(
        "cancel_all_orders_after",
        json!({"asset_class": "derivatives", "timeout": 0}),
    )
    .await
    .unwrap();
    for (method, params) in [
        ("amend_order", json!({"cl_ord_id": UUID, "order_qty": 2})),
        ("cancel_order", json!({"order_id": [UUID]})),
        (
            "batch_add",
            json!({
                "symbol": "PF_XBTUSD",
                "orders": [
                    {"order_type": "limit", "side": "buy", "order_qty": 1, "limit_price": 100},
                    {"order_type": "market", "side": "sell", "order_qty": 1},
                ],
            }),
        ),
        (
            "batch_cancel",
            json!({"orders": [UUID], "cl_ord_id": ["client-1"]}),
        ),
        ("cancel_all", json!({})),
        ("cancel_all_orders_after", json!({"timeout": 60})),
        (
            "set_preference",
            json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": 5.0}}),
        ),
        (
            "set_preference",
            json!({"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": null}}),
        ),
        ("cancel_all_orders_after", json!({"timeout": 0})),
    ] {
        let mut expected = params;
        expected["asset_class"] = "derivatives".into();
        expected["token"] = "ws-token".into();
        let frame = peer.next_json().await;
        assert_eq!(frame["method"], method);
        assert_eq!(frame["params"], expected, "{method}");
    }
    peer.push_json(
        &json!({"method": "add_order", "req_id": id, "success": false, "error": "EOrder:fixture"}),
    );
    assert_eq!(ws.recv().await.unwrap()["error"], "EOrder:fixture");
}

#[tokio::test]
async fn invalid_account_and_order_requests_are_rejected_before_sending() {
    let (mut ws, mut peer) = private().await;
    assert!(ws.subscribe_positions(Some(true), true).await.is_err());
    let btc = symbols(&["PF_XBTUSD"]);
    assert!(ws.subscribe_level3(btc.clone(), 25, true).await.is_err());
    assert!(ws.subscribe_level3(Vec::new(), 10, true).await.is_err());
    assert!(
        ws.subscribe_level3(symbols(&["BTC-USD-SWAP", "PF_XBTUSD"]), 10, true)
            .await
            .is_err()
    );
    assert!(
        ws.add_order(json!({
            "order_type": "limit", "side": "buy", "order_qty": 1, "symbol": "PF_XBTUSD",
            "limit_price": 100, "margin": true,
        }))
        .await
        .is_err()
    );
    assert!(
        ws.add_order(json!({
            "order_type": "limit", "side": "buy", "order_qty": 1, "symbol": "BTC/USD",
            "limit_price": 100,
        }))
        .await
        .is_err()
    );
    assert!(ws.cancel_after(86_401).await.is_err());
    assert!(
        ws.set_leverage_preference("PF_XBTUSD", Some(0.0))
            .await
            .is_err()
    );
    assert!(
        ws.trade_request("cancel_after", json!({"timeout": 60}))
            .await
            .is_err()
    );
    assert!(ws.trade_request("edit_order", json!({})).await.is_err());
    assert!(peer.quiet(Duration::from_millis(200)).await);
}

#[tokio::test]
async fn requests_need_a_token_and_credentials() {
    let peer = TestPeer::start().await;
    let mut ws = KrakenUnifiedPrivateWebSocket::with_urls(
        "api-key".into(),
        "c2VjcmV0".into(),
        Duration::from_secs(5),
        "http://127.0.0.1:9",
        peer.url.clone(),
    )
    .unwrap();
    assert!(ws.token().is_none());
    assert!(
        ws.subscribe_executions(true, false, None, None)
            .await
            .is_err()
    );
    assert!(ws.cancel_all().await.is_err());
    let timeout = Duration::from_secs(1);
    assert!(KrakenUnifiedPrivateWebSocket::new(" ".into(), "s".into(), timeout).is_err());
    assert!(KrakenUnifiedPrivateWebSocket::new("k".into(), " ".into(), timeout).is_err());
}

#[test]
fn default_endpoints_follow_the_official_pages() {
    let timeout = Duration::from_secs(1);
    assert_eq!(
        KrakenUnifiedPublicWebSocket::new(timeout).unwrap().url(),
        PUBLIC_URL
    );
    let private = KrakenUnifiedPrivateWebSocket::new("k".into(), "s".into(), timeout).unwrap();
    assert_eq!(private.url(), PRIVATE_URL);
    let level3 =
        KrakenUnifiedPrivateWebSocket::new_level3("k".into(), "s".into(), timeout).unwrap();
    assert_eq!(level3.url(), PUBLIC_URL);
    assert_eq!(PUBLIC_URL, "wss://uws.kraken.com/v2/public");
    assert_eq!(PRIVATE_URL, "wss://uws.kraken.com/v2/private");
}
