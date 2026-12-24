//! Page numbers, page sizes and offsets below what each exchange documents fail before any
//! request is sent, while a 0 the docs give a meaning still passes.
use crate::exchanges::*;
use crate::{DcexError, Result};
use std::time::Duration;

/// Exchange, public route, method, other valid parameters, paging parameter and its values.
type Case<'a> = (
    &'a str,
    bool,
    &'a str,
    &'a [(&'a str, &'a str)],
    &'a str,
    &'a [&'a str],
);

/// No server listens here, so a request that passes the local checks fails in transport.
const NOWHERE: &str = "http://127.0.0.1:9";
const BELOW_ONE: &[&str] = &["0", "-1", "abc"];
const NEGATIVE: &[&str] = &["-1", "abc"];
const ARCUS: &[(&str, &str)] = &[
    ("address", "0x4444444444444444444444444444444444444444"),
    ("accountIndex", "0"),
];
const ONDO: &[(&str, &str)] = &[("market", "AAPL-USD.P")];
const WALLET: &[(&str, &str)] = &[("walletAddress", "w")];
const CANDLES: &[(&str, &str)] = &[("symbol", "AAPL"), ("period", "1d"), ("adjustType", "none")];
const FUTURES_KLINE: &[(&str, &str)] = &[
    ("product_symbol", "BTC-USD-SWAP"),
    ("timeframe", "1m"),
    ("tick_type", "trade"),
];
const PARTNER: &[(&str, &str)] = &[
    ("startTime", "1699183026000"),
    ("endTime", "1699269426000"),
    ("pageSize", "100"),
];
const AFFILIATE_DATES: &[(&str, &str)] = &[("startDate", "2024-01-01"), ("endDate", "2024-01-31")];
const OTC_DATES: &[(&str, &str)] = &[("start_date", "1767225600"), ("end_date", "1767312000")];

async fn send(case: &Case<'_>, value: &str) -> Result<()> {
    let (exchange, public, method, params, key, _) = *case;
    let timeout = Duration::from_secs(1);
    let url = || NOWHERE.to_string();
    let credential = || Some("test".to_string());
    let mut pairs: Vec<(String, String)> = params
        .iter()
        .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
        .collect();
    pairs.push((key.to_string(), value.to_string()));
    macro_rules! call {
        ($client:expr) => {{
            let client = $client?;
            if public {
                client.public_request(method, pairs).await
            } else {
                client.private_request(method, pairs).await
            }
        }};
    }
    match exchange {
        "arcus" => call!(arcus::ArcusClient::public(timeout)?.with_base_url(url())),
        "binance" => call!(binance::BinanceClient::with_base_urls(
            credential(),
            credential(),
            timeout,
            url(),
            url()
        )),
        "bingx" => call!(bingx::BingxClient::with_base_url(
            credential(),
            credential(),
            timeout,
            url()
        )),
        "bitget" => call!(bitget::BitgetClient::with_base_url(
            credential(),
            credential(),
            credential(),
            timeout,
            url()
        )),
        "bybit" => call!(bybit::BybitClient::with_base_url(
            credential(),
            credential(),
            5000,
            false,
            timeout,
            url()
        )),
        "kraken" => call!(kraken::KrakenClient::with_base_urls(
            None,
            None,
            None,
            None,
            timeout,
            url(),
            url()
        )),
        "lighter" => call!(
            lighter::LighterClient::with_base_url(timeout, url())?.with_explorer_base_url(url())
        ),
        "okx" => call!(okx::OkxClient::with_base_url(
            credential(),
            credential(),
            credential(),
            "0".into(),
            timeout,
            url()
        )),
        "ondo" => call!(ondo::OndoClient::with_base_url(None, None, timeout, url())),
        other => panic!("no client for {other}"),
    }
    .map(|_| ())
}

fn names(error: &DcexError, key: &str) -> bool {
    matches!(error, DcexError::InvalidInput(message) if message.contains(key))
}

#[tokio::test]
async fn paging_values_below_the_documented_minimum_are_not_sent() {
    let cases: &[Case<'_>] = &[
        ("arcus", true, "get_open_orders", ARCUS, "limit", BELOW_ONE),
        ("arcus", true, "get_fills", ARCUS, "limit", BELOW_ONE),
        ("arcus", true, "get_spot_fills", ARCUS, "limit", BELOW_ONE),
        (
            "arcus",
            true,
            "get_interest_payments",
            ARCUS,
            "limit",
            &["1001"],
        ),
        ("arcus", true, "get_fills", ARCUS, "limit", &["1001"]),
        (
            "arcus",
            true,
            "get_transfer_updates",
            ARCUS,
            "limit",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "hashrate_resale_list",
            &[],
            "pageIndex",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "hashrate_resale_list",
            &[],
            "pageSize",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "get_dual_investment_positions",
            &[],
            "pageIndex",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "get_dual_investment_positions",
            &[],
            "pageSize",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "get_c2c_trade_history",
            &[],
            "rows",
            BELOW_ONE,
        ),
        (
            "binance",
            false,
            "prediction_query_positions",
            WALLET,
            "offset",
            NEGATIVE,
        ),
        (
            "binance",
            true,
            "prediction_market_search",
            &[("query", "a")],
            "topK",
            &["0", "51"],
        ),
        (
            "bingx",
            true,
            "get_content_v1_announcement",
            &[("contentType", "1"), ("language", "en")],
            "page",
            BELOW_ONE,
        ),
        (
            "bingx",
            false,
            "get_agent_v1_asset_partner_data",
            PARTNER,
            "pageIndex",
            BELOW_ONE,
        ),
        (
            "bingx",
            false,
            "get_wealth_v1_product_dual_currency_order_records",
            &[("pageId", "1")],
            "pageSize",
            &["0", "-1", "abc", "101"],
        ),
        (
            "bingx",
            false,
            "get_copy_trading_v1_p_futures_trader_detail",
            &[],
            "daySize",
            &["0", "31"],
        ),
        (
            "bitget",
            false,
            "broker_get_trade_volume",
            &[],
            "pageNo",
            BELOW_ONE,
        ),
        (
            "bitget",
            false,
            "affiliate_get_customer_list",
            &[],
            "pageNo",
            BELOW_ONE,
        ),
        (
            "bitget",
            false,
            "stock_plus_assets_get_cash_flow",
            &[],
            "page",
            BELOW_ONE,
        ),
        (
            "bitget",
            false,
            "stock_plus_assets_get_cash_flow",
            &[],
            "size",
            &["0", "10001"],
        ),
        (
            "bitget",
            false,
            "stock_plus_stock_quotes_get_candlestick",
            CANDLES,
            "count",
            &["0", "-1", "1001"],
        ),
        (
            "bybit",
            false,
            "get_alpha_prediction_position_list",
            &[],
            "pageIndex",
            BELOW_ONE,
        ),
        (
            "bybit",
            false,
            "get_card_reward_points_records",
            &[],
            "pageNo",
            BELOW_ONE,
        ),
        (
            "bybit",
            false,
            "get_card_reward_points_records",
            &[],
            "pageSize",
            BELOW_ONE,
        ),
        (
            "bybit",
            false,
            "get_compliance_appeal_list",
            &[],
            "pageSize",
            &["0", "101"],
        ),
        (
            "bybit",
            false,
            "get_user_escrow_sub_members",
            &[],
            "pageSize",
            BELOW_ONE,
        ),
        (
            "bybit",
            false,
            "get_user_invitation_referrals",
            &[],
            "size",
            &["0", "101"],
        ),
        (
            "bybit",
            false,
            "get_p2p_orders",
            &[("size", "1")],
            "page",
            BELOW_ONE,
        ),
        ("bybit", false, "get_p2p_my_ads", &[], "page", BELOW_ONE),
        (
            "bybit",
            false,
            "get_referral_user_invitations",
            &[],
            "page",
            NEGATIVE,
        ),
        (
            "kraken",
            true,
            "get_futures_kline",
            FUTURES_KLINE,
            "count",
            NEGATIVE,
        ),
        (
            "kraken",
            false,
            "get_earn_strategies",
            &[],
            "limit",
            BELOW_ONE,
        ),
        (
            "kraken",
            false,
            "get_custody_vaults",
            &[],
            "limit",
            &["0", "-1"],
        ),
        (
            "kraken",
            false,
            "get_custody_vaults",
            &[],
            "offset",
            &["-1"],
        ),
        (
            "kraken",
            false,
            "get_prime_settlement_batches",
            &[],
            "limit",
            &["0", "-1"],
        ),
        (
            "lighter",
            true,
            "get_explorer_market_logs",
            &[("symbol", "ETH")],
            "limit",
            BELOW_ONE,
        ),
        (
            "lighter",
            true,
            "get_explorer_market_logs",
            &[("symbol", "ETH")],
            "offset",
            NEGATIVE,
        ),
        ("lighter", false, "list_rfqs", &[], "limit", BELOW_ONE),
        ("okx", true, "get_announcements", &[], "page", BELOW_ONE),
        ("ondo", true, "get_trades", ONDO, "limit", BELOW_ONE),
        (
            "ondo",
            true,
            "get_funding_rate_history",
            ONDO,
            "limit",
            &["0", "1001"],
        ),
        ("ondo", false, "get_fills", ONDO, "limit", BELOW_ONE),
        ("ondo", false, "get_spot_orders", &[], "limit", BELOW_ONE),
    ];
    for case in cases {
        for value in case.5 {
            let error = send(case, value).await.expect_err(case.2);
            assert!(
                names(&error, case.4),
                "{} {} {}={value}: {error}",
                case.0,
                case.2,
                case.4
            );
        }
    }
}

#[tokio::test]
async fn documented_zeros_pass_the_local_checks() {
    let cases: &[Case<'_>] = &[
        // Offsets and Wealth's asset list start at 0.
        (
            "binance",
            false,
            "prediction_query_positions",
            WALLET,
            "offset",
            &["0"],
        ),
        (
            "bingx",
            false,
            "post_wealth_v1_product_dual_currency_invest_asset_list",
            &[
                ("pageSize", "10"),
                ("investmentAsset", "BTC"),
                ("exerciseAsset", "USDT"),
                ("direction", "CALL"),
            ],
            "pageIndex",
            &["0"],
        ),
        // Bybit reads 0 as the default on these lists.
        (
            "bybit",
            false,
            "get_referral_user_invitations",
            &[],
            "page",
            &["0"],
        ),
        (
            "bybit",
            false,
            "get_referral_user_invitations",
            &[],
            "pageSize",
            &["0"],
        ),
        (
            "bybit",
            false,
            "get_affiliate_affiliate_sub_list",
            AFFILIATE_DATES,
            "size",
            &["0"],
        ),
        // Kraken answers count=0 with an empty list and reads an OTC limit of 0 as 100.
        (
            "kraken",
            true,
            "get_futures_kline",
            FUTURES_KLINE,
            "count",
            &["0"],
        ),
        (
            "kraken",
            false,
            "get_otc_spot_trade_history",
            OTC_DATES,
            "limit",
            &["0"],
        ),
        ("kraken", false, "get_custody_vaults", &[], "offset", &["0"]),
        // OKX documents page 1 as the fallback.
        (
            "okx",
            false,
            "get_affiliate_invitee_list",
            &[],
            "page",
            &["0"],
        ),
    ];
    for case in cases {
        for value in case.5 {
            let error = send(case, value)
                .await
                .expect_err("no server or credentials");
            assert!(
                !names(&error, case.4),
                "{} {} {}={value}: {error}",
                case.0,
                case.2,
                case.4
            );
        }
    }
}
