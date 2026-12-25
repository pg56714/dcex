"""Exercise the Kraken Unified WebSocket derivatives clients against local peers."""

# ruff: noqa: D103
from __future__ import annotations

import copy
from collections.abc import AsyncIterator, Awaitable, Callable
from contextlib import asynccontextmanager
from typing import Any

import pytest
from aiohttp import WSMsgType, web

from dcex.ws.kraken import UnifiedLevel3Client, UnifiedPrivateClient, UnifiedPublicClient
from tests.unit.ws_test_peer import echo_peer

UUID = "6d1b345e-2821-40e2-ad83-4ecb18a06876"
SECRET = "c2VjcmV0"


def _market(channel: str, **extra: object) -> dict[str, Any]:
    params = {"channel": channel, "asset_class": "derivatives"}
    params["symbol"] = ["PF_XBTUSD", "PF_ETHUSD"]
    return {**params, **extra}


def _account(channel: str, *, asset_class: bool = True, **extra: object) -> dict[str, Any]:
    params: dict[str, Any] = {"channel": channel}
    if asset_class:
        params["asset_class"] = "derivatives"
    return {**params, "token": "ws-token", **extra}


@asynccontextmanager
async def _private_peer() -> AsyncIterator[tuple[str, str, list[dict[str, Any]], list[str]]]:
    """Serve GetWebSocketsToken and a WebSocket that records and echoes every frame."""
    received: list[dict[str, Any]] = []
    tokens: list[str] = []

    async def token(request: web.Request) -> web.Response:
        tokens.append(request.headers["API-Key"])
        assert request.headers["API-Sign"]
        assert "nonce=" in await request.text()
        return web.json_response({"error": [], "result": {"token": "ws-token", "expires": 900}})

    async def socket(request: web.Request) -> web.WebSocketResponse:
        peer = web.WebSocketResponse()
        await peer.prepare(request)
        async for message in peer:
            if message.type == WSMsgType.TEXT:
                received.append(message.json())
                await peer.send_str(message.data)
        return peer

    app = web.Application()
    app.router.add_post("/0/private/GetWebSocketsToken", token)
    app.router.add_get("/ws", socket)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    port = runner.addresses[0][1]
    try:
        yield f"http://127.0.0.1:{port}", f"ws://127.0.0.1:{port}/ws", received, tokens
    finally:
        await runner.cleanup()


async def _sent(
    client: UnifiedPublicClient | UnifiedPrivateClient | UnifiedLevel3Client,
    call: Callable[[], Awaitable[int]],
) -> tuple[int, dict[str, Any]]:
    """Send one request and read back the frame the echoing peer returns."""
    request_id = await call()
    frame = await client.recv()
    assert frame["req_id"] == request_id
    return request_id, frame


@pytest.mark.asyncio
async def test_market_channels_send_documented_derivatives_frames() -> None:
    pair = ["BTC-USD-SWAP", "PF_ETHUSD"]
    async with echo_peer() as (url, _received):
        client = UnifiedPublicClient(base_url=url, timeout=10)
        cases: list[tuple[Callable[[], Awaitable[int]], str, dict[str, Any]]] = [
            (lambda: client.subscribe_ticker(pair), "subscribe", _market("ticker", snapshot=True)),
            (lambda: client.unsubscribe_ticker(pair), "unsubscribe", _market("ticker")),
            (
                lambda: client.subscribe_orderbook(pair, depth=100, snapshot=False),
                "subscribe",
                _market("book", depth=100, snapshot=False),
            ),
            (
                lambda: client.unsubscribe_orderbook(pair, depth=100),
                "unsubscribe",
                _market("book", depth=100),
            ),
            (lambda: client.subscribe_trades(pair), "subscribe", _market("trade", snapshot=False)),
            (lambda: client.unsubscribe_trades(pair), "unsubscribe", _market("trade")),
            (
                lambda: client.subscribe_klines(pair, interval=5, tick_type="mark"),
                "subscribe",
                _market("ohlc", interval=5, tick_type="mark", snapshot=True),
            ),
            (
                lambda: client.unsubscribe_klines(pair, interval=5),
                "unsubscribe",
                _market("ohlc", interval=5),
            ),
            (
                client.subscribe_instruments,
                "subscribe",
                {"channel": "instrument", "asset_class": "derivatives", "snapshot": True},
            ),
            (
                client.unsubscribe_instruments,
                "unsubscribe",
                {"channel": "instrument", "asset_class": "derivatives"},
            ),
            (
                lambda: client.subscribe_rfqs(snapshot=False),
                "subscribe",
                {"channel": "rfqs", "asset_class": "derivatives", "snapshot": False},
            ),
            (
                client.unsubscribe_rfqs,
                "unsubscribe",
                {"channel": "rfqs", "asset_class": "derivatives"},
            ),
        ]
        try:
            await client.connect()
            for call, method, params in cases:
                request_id, frame = await _sent(client, call)
                assert frame == {"method": method, "params": params, "req_id": request_id}
            request_id, frame = await _sent(client, client.ping)
            assert frame == {"method": "ping", "req_id": request_id}
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_account_channels_use_a_fresh_token_and_asset_class_where_documented() -> None:
    async with _private_peer() as (http_url, ws_url, received, tokens):
        client = UnifiedPrivateClient(
            "key", SECRET, spot_http_base_url=http_url, ws_base_url=ws_url, timeout=10
        )
        cases: list[tuple[Callable[[], Awaitable[int]], dict[str, Any]]] = [
            (
                client.subscribe_executions,
                _account(
                    "executions",
                    snap_orders=True,
                    snap_trades=False,
                ),
            ),
            (
                lambda: client.subscribe_executions(order_status=False, ratecounter=True),
                _account(
                    "executions",
                    snap_orders=True,
                    snap_trades=False,
                    order_status=False,
                    ratecounter=True,
                ),
            ),
            (client.subscribe_balances, _account("balances", asset_class=False, snapshot=True)),
            (client.subscribe_ledgers, _account("ledgers", asset_class=False)),
            (client.subscribe_margin, _account("margin")),
            (
                lambda: client.subscribe_positions(with_margin=True),
                _account("positions", with_margin=True),
            ),
            (
                lambda: client.subscribe_positions(snapshot=False),
                _account("positions", snapshot=False),
            ),
            (client.subscribe_preferences, _account("preferences", asset_class=False)),
            (client.subscribe_quotes, _account("quotes", snapshot=True)),
        ]
        unsubscribes: list[tuple[Callable[[], Awaitable[int]], dict[str, Any]]] = [
            (client.unsubscribe_executions, _account("executions")),
            (client.unsubscribe_balances, _account("balances", asset_class=False)),
            (client.unsubscribe_ledgers, _account("ledgers", asset_class=False)),
            (client.unsubscribe_margin, _account("margin")),
            (client.unsubscribe_positions, _account("positions")),
            (client.unsubscribe_preferences, _account("preferences", asset_class=False)),
            (client.unsubscribe_quotes, _account("quotes")),
        ]
        try:
            assert client.token() is None
            assert await client.connect() == "ws-token"
            assert client.token() == "ws-token"
            for call, params in cases:
                request_id, frame = await _sent(client, call)
                assert frame == {"method": "subscribe", "params": params, "req_id": request_id}
            for call, params in unsubscribes:
                _, frame = await _sent(client, call)
                assert frame["method"] == "unsubscribe"
                assert frame["params"] == params
            assert await client.fetch_token() == "ws-token"
        finally:
            await client.close()
    assert tokens == ["key", "key"]
    assert len(received) == len(cases) + len(unsubscribes)


# Official derivatives request examples from docs.kraken.com/exchange/api-reference/unified-ws/
# (add_order, amend_order, cancel_order, cancel_all, cancel_after, batch_cancel and
# set_preference pages). The batch_add page's example names "BTC/USD", a Spot pair that
# contradicts the native derivatives ids every other page uses, so it is not replayed.
OFFICIAL_ORDER_REQUESTS = [
    {
        "method": "add_order",
        "params": {
            "asset_class": "derivatives",
            "order_type": "limit",
            "side": "buy",
            "limit_price": 26500.4,
            "order_qty": 1.2,
            "symbol": "PF_XBTUSD",
            "cl_ord_id": UUID,
            "token": "G38a1tGFzqGiUCmnegBcm8d4nfP3tytiNQz6tkCBYXY",
        },
        "req_id": 123456789,
    },
    {
        "method": "add_order",
        "params": {
            "asset_class": "derivatives",
            "order_type": "stop-loss",
            "side": "sell",
            "order_qty": 100,
            "symbol": "PF_XBTUSD",
            "triggers": {"reference": "last", "price": 29000.0, "price_type": "static"},
            "token": "G38a1tGFzqGiUCmnegBcm8d4nfP3tytiNQz6tkCBYXY",
        },
    },
    {
        "method": "add_order",
        "params": {
            "asset_class": "derivatives",
            "order_type": "limit",
            "side": "buy",
            "order_qty": 1.2,
            "symbol": "PF_XBTUSD",
            "limit_price": 28440,
            "conditional": {
                "order_type": "stop-loss-limit",
                "trigger_price": 28410,
                "limit_price": 28400,
            },
            "token": "G38a1tGFzqGiUCmnegBcm8d4nfP3tytiNQz6tkCBYXY",
        },
    },
    {
        "method": "amend_order",
        "params": {
            "asset_class": "derivatives",
            "cl_ord_id": "2c6be801-1f53-4f79-a0bb-4ea1c95dfae9",
            "limit_price": 490795,
            "order_qty": 1.2,
            "token": "PM5Qm0MDrS54l657aQAtb7AhrwN30e2LBg1nUYOd6vU",
        },
    },
    {
        "method": "amend_order",
        "params": {
            "asset_class": "derivatives",
            "order_id": "e66851e7-8721-50ed-bf43-5e6a2ddff423",
            "limit_price": 61031.3,
            "deadline": "2024-07-21T09:53:59.050Z",
            "post_only": True,
            "token": "DGB00LiKlPlLI/amQaSKUUr8niqXDb+1zwvtjp34nzk",
        },
    },
    {
        "method": "cancel_order",
        "params": {
            "asset_class": "derivatives",
            "order_id": [
                "eed6e140-fbb2-5c60-8041-ef395844b692",
                "549d5d1f-5702-5589-bf57-0ad3ed3a0842",
            ],
            "token": "zGXT1dUQQjJjy5VmGXMegdDQngXXehNo5qbMBVolwEQ",
        },
        "req_id": 123456789,
    },
    {
        "method": "cancel_all",
        "params": {
            "asset_class": "derivatives",
            "token": "weeBxllys/7kHy/zHpkATSDIS42BvDgWS2b04ZSZHZ5",
        },
        "req_id": 1234567890,
    },
    {
        "method": "cancel_all_orders_after",
        "params": {
            "asset_class": "derivatives",
            "timeout": 100,
            "token": "zwpdzWUe18Bn6h4TAMorh26+QbcMeST2B5tamfe+pgQ",
        },
        "req_id": 1234567890,
    },
    {
        "method": "batch_cancel",
        "params": {
            "asset_class": "derivatives",
            "orders": [
                "11111111-1111-4111-8111-111111111111",
                "22222222-2222-4222-8222-222222222222",
                "33333333-3333-4333-8333-333333333333",
            ],
            "token": "TxxxxxxxxxOxxxxxxxxxxKxxxxxxxExxxxxxxxN",
        },
        "req_id": 1234567890,
    },
    {
        "method": "set_preference",
        "params": {
            "asset_class": "derivatives",
            "token": "YOUR_WEBSOCKET_TOKEN",
            "leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": 5},
        },
        "req_id": 101,
    },
    {
        "method": "set_preference",
        "params": {
            "asset_class": "derivatives",
            "token": "YOUR_WEBSOCKET_TOKEN",
            "leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": None},
        },
        "req_id": 102,
    },
]


@pytest.mark.asyncio
@pytest.mark.parametrize("example", OFFICIAL_ORDER_REQUESTS)
async def test_official_order_entry_examples_are_sent_as_documented(
    example: dict[str, Any],
) -> None:
    async with _private_peer() as (http_url, ws_url, received, _tokens):
        client = UnifiedPrivateClient(
            "key", SECRET, spot_http_base_url=http_url, ws_base_url=ws_url, timeout=10
        )
        params = copy.deepcopy(example["params"])
        del params["token"]
        try:
            await client.connect()
            request_id, frame = await _sent(
                client, lambda: client.trade_request(example["method"], params)
            )
        finally:
            await client.close()
    expected = {**example["params"], "token": "ws-token"}
    assert frame == {"method": example["method"], "params": expected, "req_id": request_id}
    assert received == [frame]


@pytest.mark.asyncio
async def test_order_helpers_map_symbols_and_name_the_dead_mans_switch() -> None:
    async with _private_peer() as (http_url, ws_url, _received, _tokens):
        client = UnifiedPrivateClient(
            "key", SECRET, spot_http_base_url=http_url, ws_base_url=ws_url, timeout=10
        )
        order = {
            "order_type": "limit",
            "side": "sell",
            "order_qty": 2,
            "symbol": "BTC-USD-SWAP",
            "limit_price": 70000.5,
            "reduce_only": True,
        }
        batch = {
            "symbol": "PF_ETHUSD",
            "orders": [
                {"order_type": "limit", "side": "buy", "order_qty": 1, "limit_price": 100},
                {"order_type": "market", "side": "sell", "order_qty": 1, "cl_ord_id": UUID},
            ],
        }
        derivatives = {"asset_class": "derivatives", "token": "ws-token"}
        cases: list[tuple[Callable[[], Awaitable[int]], str, dict[str, Any]]] = [
            (
                lambda: client.add_order(order),
                "add_order",
                {**order, "symbol": "PF_XBTUSD", **derivatives},
            ),
            (
                lambda: client.amend_order({"order_id": UUID, "order_qty": 1}),
                "amend_order",
                {"order_id": UUID, "order_qty": 1, **derivatives},
            ),
            (
                lambda: client.cancel_order({"cl_ord_id": [UUID]}),
                "cancel_order",
                {"cl_ord_id": [UUID], **derivatives},
            ),
            (lambda: client.batch_add(batch), "batch_add", {**batch, **derivatives}),
            (
                lambda: client.batch_cancel({"orders": [UUID], "cl_ord_id": ["mine"]}),
                "batch_cancel",
                {"orders": [UUID], "cl_ord_id": ["mine"], **derivatives},
            ),
            (client.cancel_all, "cancel_all", derivatives),
            (
                lambda: client.cancel_after(60),
                "cancel_all_orders_after",
                {"timeout": 60, **derivatives},
            ),
            (
                lambda: client.set_leverage_preference("BTC-USD-SWAP", 5),
                "set_preference",
                {"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": 5.0}, **derivatives},
            ),
            (
                lambda: client.set_leverage_preference("PF_XBTUSD", None),
                "set_preference",
                {"leverage_mode": {"symbol": "PF_XBTUSD", "max_leverage": None}, **derivatives},
            ),
        ]
        try:
            await client.connect()
            for call, method, params in cases:
                request_id, frame = await _sent(client, call)
                assert frame == {"method": method, "params": params, "req_id": request_id}
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_level3_uses_the_token_on_its_own_connection() -> None:
    async with _private_peer() as (http_url, ws_url, _received, _tokens):
        client = UnifiedLevel3Client(
            "key", SECRET, spot_http_base_url=http_url, ws_base_url=ws_url, timeout=10
        )
        try:
            assert await client.connect() == "ws-token"
            request_id, frame = await _sent(
                client, lambda: client.subscribe_level3(["BTC-USD-SWAP"], depth=1000)
            )
            assert frame == {
                "method": "subscribe",
                "params": _account("level3", symbol=["PF_XBTUSD"], depth=1000, snapshot=True),
                "req_id": request_id,
            }
            _, frame = await _sent(client, lambda: client.unsubscribe_level3(["PF_XBTUSD"]))
            assert frame["params"] == _account("level3", symbol=["PF_XBTUSD"], depth=10)
            with pytest.raises(ValueError, match="distinct"):
                await client.subscribe_level3(["BTC-USD-SWAP", "PF_XBTUSD"])
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_invalid_requests_fail_locally_without_sending() -> None:
    async with _private_peer() as (http_url, ws_url, received, _tokens):
        public = UnifiedPublicClient(base_url=ws_url, timeout=10)
        private = UnifiedPrivateClient(
            "key", SECRET, spot_http_base_url=http_url, ws_base_url=ws_url, timeout=10
        )
        limit = {"order_type": "limit", "side": "buy", "order_qty": 1, "symbol": "PF_XBTUSD"}
        try:
            await public.connect()
            with pytest.raises(ValueError, match="Unified WebSocket"):
                await private.subscribe_executions()
            await private.connect()
            for call in [
                lambda: public.subscribe_orderbook(["PF_XBTUSD"], depth=50),
                lambda: public.subscribe_klines(["PF_XBTUSD"], interval=2),
                lambda: public.subscribe_klines(["PF_XBTUSD"], tick_type="index"),
                lambda: public.subscribe_trades([]),
                lambda: public.subscribe_ticker(["BTC/USD"]),
                lambda: public.subscribe_ticker(["OF_XBTUSD_260925_106000_C"]),
                lambda: private.subscribe_positions(snapshot=True, with_margin=True),
                lambda: private.add_order({**limit, "limit_price": 100, "margin": True}),
                lambda: private.add_order({**limit, "limit_price": 100, "cl_ord_id": "free"}),
                lambda: private.add_order(limit),
                lambda: private.add_order({**limit, "limit_price": "100"}),
                lambda: private.cancel_order({"order_userref": [1]}),
                lambda: private.batch_cancel({"orders": [UUID]}),
                lambda: private.cancel_after(86401),
                lambda: private.set_leverage_preference("PF_XBTUSD", 0),
                lambda: private.trade_request("cancel_after", {"timeout": 60}),
                lambda: private.trade_request("withdraw", {}),
            ]:
                with pytest.raises(ValueError, match="Unified WebSocket"):
                    await call()
        finally:
            await public.close()
            await private.close()
    assert received == []


# Official examples from the unified-ws heartbeat and status pages: both arrive unsolicited.
UNSOLICITED_EVENTS = [
    {"channel": "heartbeat"},
    {
        "channel": "status",
        "data": [
            {
                "api_version": "v2",
                "connection_id": 13834774380200032777,
                "system": "online",
                "version": "2.0.0",
            }
        ],
        "type": "update",
    },
]


@pytest.mark.asyncio
@pytest.mark.parametrize("event", UNSOLICITED_EVENTS)
async def test_unsolicited_status_and_heartbeat_events(event: dict[str, Any]) -> None:
    async with echo_peer(events=[event]) as (url, received):
        client = UnifiedPublicClient(base_url=url, timeout=10)
        try:
            await client.connect()
            assert await client.recv() == event
        finally:
            await client.close()
    assert received == []


@pytest.mark.asyncio
async def test_recv_rejects_non_object_events() -> None:
    async with echo_peer(events=[[1, 2]]) as (url, _received):
        client = UnifiedPublicClient(base_url=url, timeout=10)
        try:
            await client.connect()
            with pytest.raises(TypeError, match="Unified WebSocket"):
                await client.recv()
        finally:
            await client.close()


def test_default_endpoints() -> None:
    public = "wss://uws.kraken.com/v2/public"
    assert UnifiedPublicClient()._native_client.url() == public
    assert UnifiedPrivateClient("key", SECRET)._native_client.url() == (
        "wss://uws.kraken.com/v2/private"
    )
    assert UnifiedLevel3Client("key", SECRET)._native_client.url() == public
