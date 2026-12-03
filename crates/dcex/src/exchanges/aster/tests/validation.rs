use super::helpers::*;

#[test]
fn raw_auto_rejects_unsupported_path_prefixes() {
    assert_eq!(
        AsterMarket::from_path("/unknown"),
        Err(DcexError::InvalidInput(
            "unsupported Aster API path: /unknown".to_string()
        ))
    );
}

#[test]
fn product_table_resolves_canonical_symbol() {
    let table = ProductTable::new(vec![MarketInfo {
        exchange: "aster".to_string(),
        exchange_symbol: "ASTERUSDT".to_string(),
        product_symbol: "ASTER-USDT-SWAP".to_string(),
        product_type: "swap".to_string(),
        exchange_type: "PERP".to_string(),
        price_precision: "0.0001".to_string(),
        size_precision: "0.1".to_string(),
        min_size: "0.1".to_string(),
        base_currency: "ASTER".to_string(),
        quote_currency: "USDT".to_string(),
        min_notional: "5".to_string(),
        size_per_contract: "1".to_string(),
        ..MarketInfo::default()
    }]);
    let client = AsterClient::public(Duration::from_secs(1))
        .expect("client")
        .with_product_table(table);

    assert_eq!(
        client.exchange_symbol("ASTER-USDT-SWAP").expect("symbol"),
        "ASTERUSDT"
    );
}

#[test]
fn batch_orders_resolve_product_symbol_and_side() {
    let client = AsterClient::public(Duration::from_secs(1)).expect("client");
    let params = AsterParams::from_pairs(vec![(
        "batchOrders".to_string(),
        json!([
            {
                "product_symbol": "ASTER-USDT-SWAP",
                "side": "buy",
                "type": "LIMIT",
                "timeInForce": "GTC",
                "quantity": "1",
                "price": "1"
            }
        ])
        .to_string(),
    )]);
    let body = client.resolve_batch_orders(&params).expect("batch orders");
    let Value::Array(items) = serde_json::from_str(&body).expect("json") else {
        panic!("expected array");
    };
    assert_eq!(
        items[0].get("symbol"),
        Some(&Value::String("ASTERUSDT".to_string()))
    );
    assert_eq!(
        items[0].get("side"),
        Some(&Value::String("BUY".to_string()))
    );
    assert!(items[0].get("product_symbol").is_none());
}

#[test]
fn credentials_must_be_paired_and_addresses_are_validated() {
    assert!(
        AsterClient::new(
            None,
            Some("0x19e7e376e7c213b7e7e7e46cc70a5dd086daff2a".to_string()),
            None,
            Duration::from_secs(1),
        )
        .is_err()
    );
    assert!(
        AsterClient::new(
            Some("not-an-address".to_string()),
            None,
            None,
            Duration::from_secs(1),
        )
        .is_err()
    );
}

#[tokio::test]
async fn remaining_openable_notional_is_public_and_validates_leverage() {
    let (base_url, handle) = recording_server();
    let client = AsterClient::with_base_urls(
        None,
        None,
        None,
        Duration::from_secs(10),
        "http://127.0.0.1:9".into(),
        base_url,
    )
    .expect("client");
    client
        .public_request(
            "get_futures_remaining_openable_notional",
            vec![
                ("product_symbol".into(), "ASTER-USDT-SWAP".into()),
                ("leverage".into(), "5".into()),
            ],
        )
        .await
        .expect("public request");
    let line = handle.join().expect("server").expect("request");
    assert!(
        line.starts_with(
            "GET /fapi/v3/remainingOpenableNotionalValue?symbol=ASTERUSDT&leverage=5 HTTP/1.1"
        ),
        "{line}"
    );

    let client = AsterClient::with_base_urls(
        None,
        None,
        None,
        Duration::from_secs(10),
        "http://127.0.0.1:9".into(),
        "http://127.0.0.1:9".into(),
    )
    .expect("client");
    let result = client
        .public_request(
            "get_futures_remaining_openable_notional",
            vec![
                ("product_symbol".into(), "ASTER-USDT-SWAP".into()),
                ("leverage".into(), "0".into()),
            ],
        )
        .await;
    assert!(
        matches!(result, Err(crate::DcexError::InvalidInput(_))),
        "leverage 0 must be rejected locally: {result:?}"
    );
}

#[test]
fn batch_amendments_normalize_symbols_and_validate_each_order() {
    let client = AsterClient::public(Duration::from_secs(1)).expect("client");
    let params = AsterParams::from_pairs(vec![("batchOrders".into(), json!([
        {"product_symbol":"ASTER-USDT-SWAP", "orderId":123, "side":"buy", "quantity":"2", "price":"1.2"},
        {"symbol":"BTCUSDT", "origClientOrderId":"mine", "quantity":"3", "price":"2.1"}
    ]).to_string())]);
    let resolved = client
        .resolve_batch_amendments(&params)
        .expect("batch amendments");
    let orders: Value = serde_json::from_str(&resolved).expect("JSON");
    assert_eq!(orders[0]["symbol"], "ASTERUSDT");
    assert_eq!(orders[0]["side"], "BUY");
    assert!(orders[0].get("product_symbol").is_none());
    assert_eq!(orders[1]["origClientOrderId"], "mine");

    let bad = AsterParams::from_pairs(vec![(
        "batchOrders".into(),
        json!([
            {"symbol":"BTCUSDT", "orderId":123, "quantity":"0", "price":"2"}
        ])
        .to_string(),
    )]);
    assert!(client.resolve_batch_amendments(&bad).is_err());
}

#[test]
fn futures_modify_accepts_the_documented_optional_side() {
    // Docs: PUT /fapi/v3/order takes an optional side, checked against the order's side.
    let params = |side: &str| {
        AsterParams::from_pairs(vec![
            ("product_symbol".into(), "ASTER-USDT-SWAP".into()),
            ("orderId".into(), "123".into()),
            ("side".into(), side.into()),
            ("quantity".into(), "2".into()),
            ("price".into(), "1.2".into()),
        ])
    };
    crate::exchanges::aster::trade::validate_private_params(
        "modify_futures_order",
        &params("SELL"),
    )
    .expect("documented side");
    let error = crate::exchanges::aster::trade::validate_private_params(
        "modify_futures_order",
        &params("LONG"),
    )
    .expect_err("unknown side");
    assert!(matches!(error, DcexError::InvalidInput(_)), "{error}");
}

#[test]
fn spot_orders_reject_fok_which_spot_placement_does_not_support() {
    let order = |time_in_force: &str| {
        AsterParams::from_pairs(
            [
                ("side", "BUY"),
                ("type", "LIMIT"),
                ("timeInForce", time_in_force),
                ("quantity", "10"),
                ("price", "0.5"),
            ]
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .to_vec(),
        )
    };
    for allowed in ["GTC", "IOC", "GTX"] {
        crate::exchanges::aster::trade::validate_spot_order(&order(allowed)).expect(allowed);
    }
    let error =
        crate::exchanges::aster::trade::validate_spot_order(&order("FOK")).expect_err("spot FOK");
    assert!(error.to_string().contains("timeInForce"), "{error}");
}
