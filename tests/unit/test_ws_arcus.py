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
        assert native.options == [(3, None, None, None, None), (3, "BTC-USD", False, None, 50)]
        assert native.unsubscriptions == [("orders", "0x1234", 3, None)]
        default = arcus.private("0x1234")
        await default.subscribe_account()
        assert default._native_client.options == [(None, None, None, None, None)]

    asyncio.run(check())
