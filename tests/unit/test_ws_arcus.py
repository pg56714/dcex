"""Offline Arcus WebSocket channel wiring tests."""

import asyncio
from types import SimpleNamespace

import pytest

from dcex.ws import arcus


class _Native:
    def __init__(self, *, testnet: bool, timeout: float) -> None:
        self.testnet = testnet
        self.timeout = timeout
        self.subscriptions: list[tuple[str, str | None]] = []
        self.options: list[tuple[object, ...]] = []
        self.unsubscriptions: list[tuple[object, ...]] = []

    async def subscribe(self, channel: str, id: str | None, *options: object) -> None:
        self.subscriptions.append((channel, id))
        self.options.append(options)

    async def unsubscribe(self, channel: str, id: str | None, *identity: object) -> None:
        self.unsubscriptions.append((channel, id, *identity))

    async def recv(self) -> bytes:
        return b'{"type":"subscribed","channel":"markets","contents":[]}'


def test_arcus_market_and_account_subscriptions(monkeypatch: pytest.MonkeyPatch) -> None:
    """Market and address-scoped channels carry the official subscription IDs."""
    monkeypatch.setattr(arcus, "load_native", lambda: SimpleNamespace(ArcusWebSocketClient=_Native))

    async def check() -> None:
        public = arcus.PublicClient(testnet=True)
        await public.subscribe_bbo("BTC-USD")
        await public.subscribe("markets")
        assert await public.recv() == {
            "type": "subscribed",
            "channel": "markets",
            "contents": [],
        }
        assert public._native_client.subscriptions == [
            ("bbo", "BTC-USD"),
            ("markets", None),
        ]
        account = arcus.PrivateClient("0x1234")
        await account.subscribe_orders()
        await account.subscribe_fills()
        assert account._native_client.subscriptions == [
            ("orders", "0x1234"),
            ("userFills", "0x1234"),
        ]

    asyncio.run(check())


def test_arcus_session_mode_is_opt_in(monkeypatch: pytest.MonkeyPatch) -> None:
    """session=True reaches the native client; the default keeps the plain connection."""

    class Native(_Native):
        def __init__(self, *, session: bool = False, **kwargs: object) -> None:
            super().__init__(**kwargs)  # type: ignore[arg-type]
            self.session = session

    monkeypatch.setattr(arcus, "load_native", lambda: SimpleNamespace(ArcusWebSocketClient=Native))
    assert arcus.public()._native_client.session is False
    assert arcus.public(session=True)._native_client.session is True
    assert arcus.private("0x1234", session=True)._native_client.session is True


def test_arcus_options_book_frames() -> None:
    """The native options client sends the documented book and ping messages."""
    from tests.unit.test_ws_signed_trading import peer

    async def check() -> None:
        async with peer() as url:
            client = arcus.options(base_url=url)
            await client.connect()
            try:
                assert client.is_connected()
                series = {"channel": "book", "underlying": "BTC", "expiry": 1797494400}
                await client.subscribe_book("BTC", 1797494400)
                assert await client.recv() == {"op": "subscribe", **series}
                await client.unsubscribe_book("BTC", 1797494400)
                assert await client.recv() == {"op": "unsubscribe", **series}
                await client.ping()
                assert await client.recv() == {"op": "ping"}
                with pytest.raises((RuntimeError, ValueError), match="Unix seconds"):
                    await client.subscribe_book("BTC", 1797494400000)
            finally:
                await client.close()

    asyncio.run(check())


def test_arcus_account_websocket_uses_shared_address(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Address-scoped streams use the shared Arcus account address."""
    monkeypatch.setattr(arcus, "load_native", lambda: SimpleNamespace(ArcusWebSocketClient=_Native))
    monkeypatch.setenv("ARCUS_ADDRESS", "0x" + "11" * 20)
    monkeypatch.setenv("ARCUS_TESTNET_ADDRESS", "0x" + "22" * 20)
    assert arcus.PrivateClient(testnet=True).address == "0x" + "11" * 20
    assert arcus.PrivateClient(address="0x" + "33" * 20).address == "0x" + "33" * 20


def test_arcus_subaccount_streams_and_filters(monkeypatch: pytest.MonkeyPatch) -> None:
    """account_index, market, snapshot and counts reach the native subscription."""
    monkeypatch.setattr(arcus, "load_native", lambda: SimpleNamespace(ArcusWebSocketClient=_Native))

    async def check() -> None:
        account = arcus.private("0x1234", account_index=3)
        await account.subscribe_orders()
        await account.subscribe(
            "userFills", "0x1234", account_index=3, market="BTC-USD", snapshot=False, n_fills=50
        )
        await account.unsubscribe("orders", "0x1234", account_index=3)
        native = account._native_client
        unset = (None,) * 4
        assert native.options == [
            (3, None, None, None, None, *unset),
            (3, "BTC-USD", False, None, 50, *unset),
        ]
        assert native.unsubscriptions == [("orders", "0x1234", 3, None, None, None)]
        default = arcus.private("0x1234")
        await default.subscribe_account()
        assert default._native_client.options == [(None,) * 9]

    asyncio.run(check())


def test_arcus_book_views_and_throttle(monkeypatch: pytest.MonkeyPatch) -> None:
    """Order-book view fields and the throttle reach the native subscription in order."""
    monkeypatch.setattr(arcus, "load_native", lambda: SimpleNamespace(ArcusWebSocketClient=_Native))

    async def check() -> None:
        public = arcus.public()
        await public.subscribe(
            "l2Orderbook", "BTC-USD", snapshot=False, n_levels=50, sig_figs=5, round_step=2
        )
        await public.subscribe("bbo", "BTC-USD", throttle_ms=250)
        await public.unsubscribe("l2Orderbook", "BTC-USD", sig_figs=5, round_step=2)
        native = public._native_client
        assert native.options == [
            (None, None, False, None, None, 50, 5, 2, None),
            (None, None, None, None, None, None, None, None, 250),
        ]
        assert native.unsubscriptions == [("l2Orderbook", "BTC-USD", None, None, 5, 2)]

    asyncio.run(check())
