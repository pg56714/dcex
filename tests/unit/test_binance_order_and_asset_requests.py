"""Offline coverage for binance order and asset requests."""
# ruff: noqa: ANN001, ANN201, D103


from urllib.parse import parse_qsl, urlsplit

import pytest

from tests.unit.native_http_helpers import _http_server
from tests.unit.test_binance_batch_orders import batch_client, batch_kwargs, invoke


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_binance_partial_cancel_replace_has_structured_outcomes(asynchronous):
    from dcex.utils.errors import FailedRequestError

    outcomes = {
        "cancelResult": "SUCCESS",
        "newOrderResult": "FAILURE",
        "cancelResponse": {"orderId": 1},
        "newOrderResponse": {"code": -2010, "msg": "Rejected"},
    }
    with _http_server({"code": -2021, "msg": "Partial failure", "data": outcomes}, 409) as (
        base,
        _,
    ):
        async with batch_client(asynchronous, base) as client:
            with pytest.raises(FailedRequestError) as caught:
                await invoke(
                    client,
                    "cancel_replace_spot_order",
                    product_symbol="BTC-USDT-SPOT",
                    side="BUY",
                    order_type="MARKET",
                    cancel_replace_mode="ALLOW_FAILURE",
                    quantity="1",
                    cancel_order_id=1,
                )
            assert caught.value.response_data == outcomes


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    "method,kwargs,path",
    [
        ("wallet_dust_transfer", {"asset": ["ETH", "LTC"]}, "/sapi/v1/asset/dust"),
        (
            "place_spot_sor_order",
            {"symbol": "BTCUSDT", "side": "BUY", "order_type": "MARKET", "quantity": "1"},
            "/api/v3/sor/order",
        ),
        ("sign_futures_tradfi_perps_contract", {}, "/fapi/v1/stock/contract"),
        # market_type defaults to spot only without a product_symbol; the symbol decides otherwise.
        ("get_all_open_orders", {}, "/api/v3/openOrders"),
        ("get_all_open_orders", {"product_symbol": "BTC-USDT-SWAP"}, "/fapi/v1/openOrders"),
        ("liquidate_margin_account", {"kind_type": "MARGIN"}, "/sapi/v1/margin/manual-liquidation"),
        (
            "set_coin_futures_leverage",
            {"product_symbol": "BTCUSD_PERP", "leverage": 3},
            "/dapi/v1/leverage",
        ),
        (
            "amend_futures_batch_orders",
            {
                "orders": [
                    {
                        "symbol": "BTCUSDT",
                        "side": "BUY",
                        "quantity": "1",
                        "price": "10",
                        "orderId": 1,
                    }
                ]
            },
            "/fapi/v1/batchOrders",
        ),
    ],
)
async def test_binance_order_and_asset_names_and_fields(asynchronous, method, kwargs, path):
    payload = [{"orderId": 1}] if "batch" in method else {"ok": True}
    with _http_server(payload) as (base, received):
        async with batch_client(asynchronous, base) as client:
            await invoke(client, method, **kwargs)
        request = next(r for r in list(received.queue) if urlsplit(r["path"]).path == path)
    pairs = parse_qsl(urlsplit(request["path"]).query or request["body"])
    if method == "wallet_dust_transfer":
        assert [v for k, v in pairs if k == "asset"] == ["ETH,LTC"]
    if method == "set_coin_futures_leverage":
        assert dict(pairs)["symbol"] == "BTCUSD_PERP"


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    "method,verb,path",
    [
        ("place_coin_futures_algo_order", "POST", "/dapi/v1/algoOrder"),
        ("cancel_coin_futures_algo_order", "DELETE", "/dapi/v1/algoOrder"),
        ("get_coin_futures_algo_order", "GET", "/dapi/v1/algoOrder"),
        ("cancel_all_coin_futures_algo_open_orders", "DELETE", "/dapi/v1/algoOpenOrders"),
        ("get_coin_futures_open_algo_orders", "GET", "/dapi/v1/openAlgoOrders"),
        ("get_all_coin_futures_algo_orders", "GET", "/dapi/v1/allAlgoOrders"),
    ],
)
async def test_coin_algo_passthrough_wire(asynchronous, method, verb, path):
    import hashlib
    import hmac

    fields = {
        "place_coin_futures_algo_order": {
            "algoType": "CONDITIONAL",
            "symbol": "BTCUSD_PERP",
            "side": "SELL",
            "type": "STOP_MARKET",
            "quantity": "1",
            "triggerPrice": "49000",
            "priceProtect": "true",
        },
        "cancel_all_coin_futures_algo_open_orders": {"symbol": "BTCUSD_PERP"},
        "get_coin_futures_open_algo_orders": {"symbol": "BTCUSD_PERP", "algoType": "CONDITIONAL"},
        "get_all_coin_futures_algo_orders": {"symbol": "BTCUSD_PERP", "limit": "100"},
    }.get(method, {"algoId": "123"})
    with _http_server() as (base, received):
        async with batch_client(asynchronous, base) as client:
            await invoke(client, method, fields=fields)
        requests = [received.get_nowait() for _ in range(received.qsize())]
    request = next(r for r in requests if not urlsplit(r["path"]).path.endswith("/time"))
    assert request["method"] == verb
    assert urlsplit(request["path"]).path == path
    query = request["body"] if verb == "POST" else urlsplit(request["path"]).query
    values = dict(parse_qsl(query))
    signature = values.pop("signature")
    assert (
        signature
        == hmac.new(
            b"secret", query.rsplit("&signature=", 1)[0].encode(), hashlib.sha256
        ).hexdigest()
    )
    assert values.pop("timestamp").isdigit()
    values.pop("recvWindow", None)
    assert values == fields
    if verb != "POST":
        assert request["body"] == ""
    assert request["api_key"] == "key"


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    "method,fields",
    [
        ("place_coin_futures_algo_order", {"symbol": "BTCUSD_PERP", "side": "SELL"}),
        ("cancel_coin_futures_algo_order", {"symbol": "BTCUSD_PERP"}),
        ("get_all_coin_futures_algo_orders", {"symbol": "BTCUSD_PERP", "limit": "1001"}),
        ("cancel_all_coin_futures_algo_open_orders", {}),
    ],
)
async def test_coin_algo_fields_follow_the_official_schema(asynchronous, method, fields):
    with _http_server() as (base, received):
        async with batch_client(asynchronous, base) as client:
            with pytest.raises(ValueError):
                await invoke(client, method, fields=fields)
        paths = [urlsplit(r["path"]).path for r in list(received.queue)]
    assert all(path.endswith("/time") for path in paths)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    "method", ["amend_futures_batch_orders", "amend_coin_futures_batch_orders"]
)
async def test_batch_amend_rejects_undocumented_reduce_only(asynchronous, method):
    kwargs = batch_kwargs(method)
    kwargs["orders"][0]["reduceOnly"] = True
    with _http_server() as (base, received):
        async with batch_client(asynchronous, base) as client:
            with pytest.raises(ValueError, match="unsupported order field"):
                await invoke(client, method, **kwargs)
        assert received.empty()


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    "method,kwargs",
    [
        ("set_coin_futures_leverage", {"product_symbol": "BTCUSDT", "leverage": 3}),
        ("cancel_coin_futures_batch_orders", {"product_symbol": "BTCUSDT", "order_ids": [1]}),
        (
            "place_coin_futures_batch_orders",
            {
                "orders": [
                    {"product_symbol": "BTCUSDT", "side": "BUY", "type": "MARKET", "quantity": "1"}
                ]
            },
        ),
    ],
)
async def test_coin_m_rejects_native_usdt_symbol(asynchronous, method, kwargs):
    with _http_server() as (base, received):
        async with batch_client(asynchronous, base) as client:
            with pytest.raises(ValueError, match="market"):
                await invoke(client, method, **kwargs)
        assert received.empty()


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_options_mmp_zero_matches_official_inclusive_minimum(asynchronous):
    from tests.unit.test_binance_risk_endpoints import test_risk_wire

    await test_risk_wire(
        asynchronous,
        "set_options_mmp_config",
        {
            "underlying": "BTCUSDT",
            "window_time": 0,
            "frozen_time": 0,
            "qty_limit": "1",
            "delta_limit": "2.5",
        },
        "POST",
        "/eapi/v1/mmpSet",
        {
            "underlying": "BTCUSDT",
            "windowTimeInMilliseconds": "0",
            "frozenTimeInMilliseconds": "0",
            "qtyLimit": "1",
            "deltaLimit": "2.5",
        },
        True,
        False,
    )
