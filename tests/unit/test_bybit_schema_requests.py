"""Exercise additional V5 routes against independent official HTTP examples."""

import hashlib
import hmac
import inspect
import json
from pathlib import Path
from urllib.parse import parse_qsl, urlsplit

import pytest

from tests.unit.native_http_helpers import _http_server
from tests.unit.test_bybit_endpoint_coverage import _native_client

CASES = json.loads(
    (Path(__file__).parents[1] / "fixtures/bybit_request_cases.json").read_text(encoding="utf-8")
)["cases"]


def wire_string(value):
    if isinstance(value, (bool, list, dict)):
        return json.dumps(value, separators=(",", ":"))
    return str(value)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("case", CASES, ids=lambda c: c["name"])
async def test_full_official_request_and_signature(case, asynchronous):
    from dcex.async_support.bybit.client import Client as AsyncClient
    from dcex.bybit.client import Client

    with _http_server({"retCode": 0, "retMsg": "OK", "result": {}}) as (base, received):
        client = (AsyncClient if asynchronous else Client)(
            api_key="api-key",
            api_secret="api-secret",
            sync_server_time=False,
            preload_product_table=False,
        )
        if asynchronous:
            await client.async_init()
        client._native_client = _native_client(base)
        try:
            result = getattr(client, case["name"])(**case["kwargs"])
            if inspect.isawaitable(result):
                await result
        finally:
            result = client.close()
            if inspect.isawaitable(result):
                await result
        request = received.get(timeout=10)
        assert received.empty()
    url = urlsplit(request["path"])
    assert (request["method"], url.path) == (case["method"], case["path"])
    if case["method"] == "GET":
        assert request["body"] == ""
        assert dict(parse_qsl(url.query)) == {k: wire_string(v) for k, v in case["wire"].items()}
        payload = url.query
    else:
        assert url.query == ""
        assert json.loads(request["body"]) == case["wire"]
        payload = request["body"]
    if case["signed"]:
        assert request["X-BAPI-API-KEY"] == "api-key"
        preimage = request["X-BAPI-TIMESTAMP"] + "api-key" + request["X-BAPI-RECV-WINDOW"] + payload
        assert (
            request["X-BAPI-SIGN"]
            == hmac.new(
                b"api-secret",
                preimage.encode(),
                hashlib.sha256,
            ).hexdigest()
        )
    else:
        assert "X-BAPI-SIGN" not in request
        assert "X-BAPI-API-KEY" not in request


@pytest.mark.parametrize(
    "name,params,error",
    [
        (
            "create_withdrawal",
            {
                "coin": "USDT",
                "address": "test",
                "amount": "1",
                "timestamp": "1",
                "accountType": "FUND",
            },
            "chain is required",
        ),
        ("submit_event_quote", {"symbol": "ETH", "amount": "1"}, "orderLinkId.*required"),
        (
            "submit_event_quote",
            {
                "symbol": "ETH",
                "orderLinkId": "q1",
                "grossPayoutRatio": "0.5",
                "amount": "1",
                "cancelAfterMs": "-1",
            },
            "cancelAfterMs must be 0 or a positive",
        ),
        (
            "submit_event_quote",
            {
                "symbol": "ETH",
                "orderLinkId": "q1",
                "grossPayoutRatio": "0.5",
                "amount": "1",
                "cancelAfterMs": "1.5",
            },
            "integer",
        ),
        (
            "set_mmp_config",
            {
                "baseCoin": "BTC",
                "window": "1",
                "frozenPeriod": "1",
                "qtyLimit": "1",
                "deltaLimit": "1",
                "unknown": "x",
            },
            "unknown parameter",
        ),
        (
            "request_grid_validate_input",
            {"symbol": "BTCUSDT", "cell_number": "1.5", "min_price": "1", "max_price": "2"},
            "integer",
        ),
        ("set_margin_trade_auto_repay", {"autoRepay": "2"}, "autoRepay must be 1"),
        ("cancel_all_event_quotes", {}, "symbol.*required"),
        ("get_card_limit", {"cardId": " "}, "cardId.*empty"),
        ("set_crypto_loan_common_loan_position", {"alias": "hedge"}, "mode is required"),
        ("set_crypto_loan_common_loan_position", {"positionId": ""}, "positionId must not be empty"),
        ("set_crypto_loan_common_loan_position", {"mode": "1"}, "mode must be 0"),
        (
            "get_ins_liquidity_performance",
            {"targetId": "t", "dateHour": "2026-12-15T00:00:00Z"},
            "dateHour must be a UTC hour",
        ),
        (
            "get_ins_liquidity_performance",
            {"targetId": "t", "dateHour": "2026-12-15T00:30:00"},
            "dateHour must be a UTC hour",
        ),
        (
            "create_withdrawal",
            {
                "coin": "USDT",
                "chain": "ETH",
                "address": "test",
                "amount": "1",
                "timestamp": "1",
                "accountType": "FUND",
                "questionnaire": "not json",
            },
            "questionnaire must be a JSON object",
        ),
        (
            "create_withdrawal",
            {
                "coin": "USDT",
                "chain": "ETH",
                "address": "test",
                "amount": "1",
                "timestamp": "1",
                "accountType": "FUND",
                "beneficiary": "{}",
            },
            "unknown parameter",
        ),
        (
            "create_tax_report",
            {"type": "TRADE", "number": "2", "startTime": "1669261057", "endTime": "1669261057"},
            "endTime must be later",
        ),
        (
            "create_tax_report",
            {"type": "TRADE", "number": "2", "startTime": "1669261057", "endTime": "1667264621"},
            "startTime must not be after endTime",
        ),
        (
            "create_tax_report",
            {"type": "TRADE", "number": "2", "startTime": "1667260800", "endTime": "1672531200"},
            "at most 60 days",
        ),
        (
            "create_tax_report",
            {"type": "TRADE", "number": "2", "startTime": "1667264621000", "endTime": "-1"},
            "UNIX seconds",
        ),
        (
            "create_tax_report",
            {
                "type": "TRADE",
                "number": "2",
                "startTime": "1667264621000",
                "endTime": "1669261057000",
            },
            "UNIX seconds",
        ),
        (
            "create_tax_report",
            {"type": "ALL", "number": "1", "startTime": "1667264621", "endTime": "1669261057"},
            "type must be TRADE",
        ),
        (
            "create_tax_report",
            {"type": "P&L", "number": "2", "startTime": "1667264621", "endTime": "1669261057"},
            "number must be 1 to 1",
        ),
        ("get_tax_report_status", {"queryId": ""}, "queryId.*empty"),
        (
            "create_p2p_ad",
            {
                "tokenId": "USDT",
                "currencyId": "EUR",
                "side": "0",
                "priceType": "1",
                "premium": "",
                "price": "0.92",
                "minAmount": "20",
                "maxAmount": "45000",
                "paymentIds": '["7110"]',
                "remark": "test",
                "tradingPreferenceSet": "{}",
                "quantity": "20000",
                "paymentPeriod": "15",
                "itemType": "ORIGIN",
            },
            "premium is required for a variable-rate ad",
        ),
        ("get_p2p_orders", {"page": "1", "size": "31"}, "size must be 1 to 30"),
        (
            "send_p2p_chat_message",
            {"message": "hi", "contentType": "gif", "sessionId": "s", "orderId": "1"},
            "contentType must be str, pic, pdf or video",
        ),
        (
            "review_p2p_seller_cancel_request",
            {"orderId": "1", "examineResult": "REJECT"},
            "rejectReason is required to reject",
        ),
        ("get_p2p_order_detail", {"orderId": ""}, "orderId.*empty"),
    ],
)
def test_invalid_request_rejected_without_transport(name, params, error):
    client = _native_client("http://127.0.0.1:1")
    public = name == "request_grid_validate_input"
    with pytest.raises(ValueError, match=error):
        getattr(client, "public_request_json" if public else "private_request_json")(
            name, list(params.items())
        )


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_event_quote_sends_cancel_after_ms_as_a_json_integer(asynchronous):
    from dcex.async_support.bybit.client import Client as AsyncClient
    from dcex.bybit.client import Client

    with _http_server({"retCode": 0, "retMsg": "OK", "result": {}}) as (base, received):
        client = (AsyncClient if asynchronous else Client)(
            api_key="api-key",
            api_secret="api-secret",
            sync_server_time=False,
            preload_product_table=False,
        )
        if asynchronous:
            await client.async_init()
        client._native_client = _native_client(base)
        try:
            result = client.submit_event_quote(
                symbol="ETHUSDT-28AUG26-2450-2570-OUT",
                order_link_id="q1",
                gross_payout_ratio="0.5",
                amount="100",
                cancel_after_ms=0,
            )
            if inspect.isawaitable(result):
                await result
        finally:
            result = client.close()
            if inspect.isawaitable(result):
                await result
        request = received.get(timeout=10)
    assert json.loads(request["body"])["cancelAfterMs"] == 0
