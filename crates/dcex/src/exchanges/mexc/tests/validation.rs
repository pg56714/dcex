use super::helpers::*;

#[tokio::test]
async fn advanced_contract_orders_reject_missing_required_fields_before_transport() {
    let empty = params::MexcParams::from_pairs(Vec::new());
    let error = client()
        .trade_private_request("amend_contract_limit_order", &empty)
        .await
        .expect_err("missing order ID");
    assert!(error.to_string().contains("orderId"));

    let tpsl = params::MexcParams::from_pairs(vec![
        ("lossTrend".into(), "1".into()),
        ("profitTrend".into(), "1".into()),
        ("positionId".into(), "7".into()),
        ("vol".into(), "1".into()),
    ]);
    let error = client()
        .trade_private_request("place_contract_position_tpsl", &tpsl)
        .await
        .expect_err("TP/SL price required");
    assert!(error.to_string().contains("stopLossPrice"));
}

#[tokio::test]
async fn universal_transfers_take_otc_and_reject_unknown_accounts() {
    // MEXC spot change log 2026-09-11: fromAccountType/toAccountType also take OTC.
    let transfer = |from: &str| {
        params::MexcParams::from_pairs(vec![
            ("fromAccountType".into(), from.into()),
            ("toAccountType".into(), "SPOT".into()),
            ("asset".into(), "USDT".into()),
            ("amount".into(), "1".into()),
        ])
    };
    let error = client()
        .account_private_request("user_universal_transfer", &transfer("MARGIN"))
        .await
        .expect_err("unknown account type");
    assert!(error.to_string().contains("fromAccountType"), "{error}");
    // OTC passes validation; unit tests then stop at the transport, before any exchange.
    let error = client()
        .account_private_request("user_universal_transfer", &transfer("OTC"))
        .await
        .expect_err("no exchange in unit tests");
    assert!(!error.to_string().contains("AccountType"), "{error}");
    let history = params::MexcParams::from_pairs(vec![
        ("fromAccountType".into(), "OTC".into()),
        ("toAccountType".into(), "FUTURES".into()),
    ]);
    let error = client()
        .account_private_request("get_user_universal_transfer_history", &history)
        .await
        .expect_err("no exchange in unit tests");
    assert!(!error.to_string().contains("AccountType"), "{error}");
}

/// (method, params, expected message part).
type BrokerCase = (
    &'static str,
    &'static [(&'static str, &'static str)],
    &'static str,
);

/// Each case breaks one documented Broker rule; the request is rejected before transport.
#[tokio::test]
async fn broker_routes_reject_values_outside_the_docs() {
    let cases: &[BrokerCase] = &[
        (
            "get_broker_sub_accounts",
            &[("limit", "201")],
            "limit must be between 1 and 200",
        ),
        (
            "get_broker_sub_accounts",
            &[("page", "0")],
            "page must be between 1",
        ),
        (
            "get_broker_universal_transfer_history",
            &[
                ("fromAccountType", "SPOT"),
                ("toAccountType", "FUTURES"),
                ("limit", "501"),
            ],
            "limit must be between 1 and 500",
        ),
        (
            "get_broker_universal_transfer_history",
            &[("fromAccountType", "MARGIN"), ("toAccountType", "SPOT")],
            "fromAccountType",
        ),
        (
            "get_broker_universal_transfer_history",
            &[
                ("fromAccountType", "SPOT"),
                ("toAccountType", "FUTURES"),
                ("clientTranId", "short"),
            ],
            "clientTranId must be 32",
        ),
        (
            "get_broker_sub_account_deposit_history",
            &[("status", "13")],
            "status must be between 1 and 12",
        ),
        (
            "get_broker_all_sub_account_deposit_history",
            &[("startTime", "2000"), ("endTime", "1000")],
            "startTime must not be after endTime",
        ),
        (
            "get_broker_rebate_history",
            &[("pageSize", "0")],
            "pageSize must be between 1",
        ),
        (
            "create_broker_sub_account_api_key",
            &[
                ("subAccount", "mexc1"),
                ("permissions", "SPOT_ACCOUNT_READ,READ_ONLY"),
                ("note", "n"),
            ],
            "Broker permissions",
        ),
        (
            "create_broker_sub_account_api_key",
            &[
                ("subAccount", "mexc1"),
                ("permissions", "SPOT_ACCOUNT_READ, SPOT_ACCOUNT_WRITE"),
                ("note", "n"),
            ],
            "Broker permissions",
        ),
        (
            "create_broker_sub_account_api_key",
            &[
                ("subAccount", "mexc1"),
                ("permissions", "SPOT_ACCOUNT_READ"),
                ("ip", "1.1.1.1,,2.2.2.2"),
                ("note", "n"),
            ],
            "without empty items",
        ),
        (
            "create_broker_sub_account_api_key",
            &[("subAccount", "mexc1"), ("note", "n")],
            "permissions",
        ),
        (
            "create_broker_sub_account",
            &[
                ("subAccount", "mexc1"),
                ("note", "n"),
                ("password", "plain-text-secret"),
            ],
            "MD5 digest",
        ),
        (
            "create_broker_withdrawal",
            &[
                ("coin", "USDT"),
                ("network", "TRC20"),
                ("address", "T1"),
                ("amount", "0"),
            ],
            "positive plain decimal",
        ),
        (
            "create_broker_universal_transfer",
            &[
                ("fromAccountType", "SPOT"),
                ("toAccountType", "OTC"),
                ("asset", "USDT"),
                ("amount", "1"),
            ],
            "toAccountType",
        ),
        (
            "enable_broker_sub_account_futures",
            &[("subAccount", "mexc1"), ("isFuturesEnabled", "true")],
            "unsupported MEXC parameter: isFuturesEnabled",
        ),
    ];
    for (method, params, expected) in cases {
        let pairs = params
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let error = client()
            .private_request(method, pairs)
            .await
            .expect_err("rejected before transport");
        let message = error.to_string();
        assert!(message.contains(expected), "{method}: {message}");
        assert!(
            !message.contains("plain-text-secret"),
            "{method}: {message}"
        );
    }
    // Twenty-one addresses are one more than the page allows.
    let ips = (1..=21).map(|n| format!("10.0.0.{n}")).collect::<Vec<_>>();
    let error = client()
        .private_request(
            "create_broker_sub_account_api_key",
            vec![
                ("subAccount".into(), "mexc1".into()),
                ("permissions".into(), "SPOT_ACCOUNT_READ".into()),
                ("ip".into(), ips.join(",")),
                ("note".into(), "n".into()),
            ],
        )
        .await
        .expect_err("too many addresses");
    assert!(error.to_string().contains("at most 20"), "{error}");
}

/// (method, params, expected message part).
type P2pCase = (
    &'static str,
    Vec<(&'static str, &'static str)>,
    &'static str,
);

/// Each case breaks one documented P2P rule; the request is rejected before transport.
#[tokio::test]
async fn p2p_routes_reject_values_outside_the_docs() {
    const AD: &[(&str, &str)] = &[
        ("payTimeLimit", "15"),
        ("price", "5.5"),
        ("coinId", "USDT"),
        ("fiatUnit", "GBP"),
        ("minSingleTransAmount", "10"),
        ("maxSingleTransAmount", "1000"),
        ("userAllTradeCountMin", "0"),
        ("userAllTradeCountMax", "100"),
    ];
    let sell = [
        ("side", "SELL"),
        ("payMethod", "101"),
        ("initQuantity", "2"),
    ];
    let buy = [
        ("side", "BUY"),
        ("paymethodIds", "1,2"),
        ("initQuantity", "2"),
    ];
    let ad = |extra: &[(&'static str, &'static str)]| {
        let mut pairs = AD.to_vec();
        for &(key, value) in extra {
            pairs.retain(|&(existing, _)| existing != key);
            pairs.push((key, value));
        }
        pairs
    };
    let cases: Vec<P2pCase> = vec![
        (
            "get_p2p_my_ads",
            vec![("limit", "11")],
            "limit must be between 1 and 10",
        ),
        (
            "get_p2p_my_ads",
            vec![("advStatus", "OPEN,SOLD")],
            "P2P enum",
        ),
        (
            "get_p2p_my_ads",
            vec![("side", "buy")],
            "unsupported MEXC side",
        ),
        (
            "get_p2p_my_ads",
            vec![("kycLevel", "FULL")],
            "unsupported MEXC kycLevel",
        ),
        (
            "get_p2p_my_ads",
            vec![("startTime", "2000"), ("endTime", "1000")],
            "startTime must not be after endTime",
        ),
        (
            "get_p2p_my_ads",
            vec![("page", "0")],
            "page must be between 1",
        ),
        (
            "get_p2p_ads",
            vec![("fiatUnit", "BRL"), ("coinId", "USDT"), ("amount", "0")],
            "amount",
        ),
        (
            "get_p2p_ads",
            vec![
                ("fiatUnit", "BRL"),
                ("coinId", "USDT"),
                ("allowTrade", "yes"),
            ],
            "allowTrade",
        ),
        (
            "get_p2p_maker_orders",
            vec![
                ("startTime", "1"),
                ("endTime", "2"),
                ("orderDealState", "DONE,FINISHED"),
            ],
            "P2P enum",
        ),
        (
            "get_p2p_orders",
            vec![("lastCreateTime", "1700000500000")],
            "lastCreateTime and lastId must be provided together",
        ),
        (
            "get_p2p_orders",
            vec![("orderDealState", "DONE,PAID")],
            "orderDealState",
        ),
        (
            "create_p2p_order",
            vec![("advNo", "a1"), ("tradableQuantity", "-1")],
            "tradableQuantity",
        ),
        (
            "release_p2p_order_assets",
            vec![("advOrderNo", "d1"), ("notifyType", "EMAIL")],
            "unsupported MEXC notifyType",
        ),
        ("cancel_p2p_order", vec![("advOrderNo", "d1")], "cancelType"),
        (
            "save_p2p_ad",
            ad(&[("side", "BUY"), ("paymethodIds", "1")]),
            "initQuantity is required",
        ),
        (
            "save_p2p_ad",
            ad(&[("side", "SELL"), ("initQuantity", "2")]),
            "payMethod is required",
        ),
        (
            "save_p2p_ad",
            ad(&[("side", "BUY"), ("initQuantity", "2")]),
            "paymethodIds is required",
        ),
        (
            "save_p2p_ad",
            ad(&[sell[0], sell[1], sell[2], ("paymethodIds", "1")]),
            "mutually exclusive",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("priceType", "1")]),
            "priceRatio is required",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("priceType", "2")]),
            "priceType must be between 0 and 1",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("priceRatio", "-0.5")]),
            "priceRatio",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("price", "0")]),
            "price",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("display", "3")]),
            "display must be between 1 and 2",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("supportKycCountry", "US,,GB")]),
            "at most 10",
        ),
        (
            "save_p2p_ad",
            ad(&[buy[0], buy[1], buy[2], ("overVerify", r#"{"types":[1]}"#)]),
            "SELL ads only",
        ),
        (
            "save_p2p_ad",
            ad(&[
                sell[0],
                sell[1],
                sell[2],
                ("overVerify", r#"{"types":[1,2,3,4]}"#),
            ]),
            "1 to 3 distinct values",
        ),
        (
            "save_p2p_ad",
            ad(&[
                sell[0],
                sell[1],
                sell[2],
                ("overVerify", r#"{"types":[1,1]}"#),
            ]),
            "1 to 3 distinct values",
        ),
        (
            "save_p2p_ad",
            ad(&[
                sell[0],
                sell[1],
                sell[2],
                ("overVerify", r#"{"types":[7]}"#),
            ]),
            "1 to 3 distinct values",
        ),
        (
            "save_p2p_ad",
            ad(&[
                sell[0],
                sell[1],
                sell[2],
                ("overVerify", r#"{"types":[1,6]}"#),
            ]),
            "otherText is required with type 6",
        ),
        (
            "save_p2p_ad",
            ad(&[
                sell[0],
                sell[1],
                sell[2],
                ("overVerify", r#"{"types":[1],"otherText":"x"}"#),
            ]),
            "otherText goes only with type 6",
        ),
        (
            "save_p2p_ad",
            ad(&[sell[0], sell[1], sell[2], ("overVerify", "[1,3]")]),
            "overVerify must be a JSON object",
        ),
        (
            "save_p2p_ad",
            ad(&[sell[0], sell[1], sell[2], ("supplyQuantity", "-1")]),
            "supplyQuantity",
        ),
        (
            "adjust_p2p_ad_quantity",
            vec![("advNo", "a1"), ("targetQuantity", "0")],
            "targetQuantity",
        ),
        (
            "set_p2p_ad_state",
            vec![("advNo", "a1"), ("open", "1")],
            "open",
        ),
        (
            "get_p2p_chat_messages",
            vec![("conversationId", "1"), ("page", "1"), ("limit", "51")],
            "limit must be between 1 and 50",
        ),
        (
            "get_p2p_chat_messages",
            vec![
                ("conversationId", "1"),
                ("page", "1"),
                ("limit", "20"),
                ("chatMessageType", "TEXT"),
            ],
            "unsupported MEXC chatMessageType",
        ),
        (
            "get_p2p_chat_messages",
            vec![
                ("conversationId", "1"),
                ("page", "1"),
                ("limit", "20"),
                ("sort", "desc"),
            ],
            "unsupported MEXC sort",
        ),
        (
            "get_p2p_chat_file_url",
            vec![("fileId", "f1"), ("url", "x")],
            "unsupported MEXC parameter: url",
        ),
    ];
    for (method, params, expected) in cases {
        let pairs = params
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        let error = client()
            .private_request(method, pairs)
            .await
            .expect_err("rejected before transport");
        let message = error.to_string();
        assert!(message.contains(expected), "{method} {params:?}: {message}");
    }
    // Eleven countries are one more than the page allows.
    let countries = (0..11).map(|n| format!("C{n}")).collect::<Vec<_>>();
    let mut pairs: Vec<(String, String)> = ad(&[buy[0], buy[1], buy[2]])
        .into_iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect();
    pairs.push(("supportKycCountry".into(), countries.join(",")));
    let error = client()
        .private_request("save_p2p_ad", pairs)
        .await
        .expect_err("too many countries");
    assert!(error.to_string().contains("at most 10"), "{error}");
}

#[tokio::test]
async fn multi_asset_mode_rejects_non_boolean_path_value() {
    let params = params::MexcParams::from_pairs(vec![("isMultiAssetMode".into(), "yes".into())]);
    let error = client()
        .account_private_request("change_contract_multi_asset_mode", &params)
        .await
        .expect_err("mode must be true or false");
    assert!(error.to_string().contains("isMultiAssetMode"));
}

#[test]
fn exchange_symbol_uses_product_table_when_available() {
    let table = ProductTable::new(vec![MarketInfo {
        exchange: "mexc".to_string(),
        exchange_symbol: "NVIDIA_USDT".to_string(),
        product_symbol: "NVDA-USDT-SWAP".to_string(),
        product_type: "swap".to_string(),
        exchange_type: "linear".to_string(),
        price_precision: "0.1".to_string(),
        size_precision: "1".to_string(),
        min_size: "1".to_string(),
        base_currency: "NVDA".to_string(),
        quote_currency: "USDT".to_string(),
        min_notional: "0".to_string(),
        size_per_contract: "1".to_string(),
        ..MarketInfo::default()
    }]);
    let client = client().with_product_table(table);

    assert_eq!(
        client
            .exchange_symbol("NVDA-USDT-SWAP", "_")
            .expect("symbol"),
        "NVIDIA_USDT"
    );
}
