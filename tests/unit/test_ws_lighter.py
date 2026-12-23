# ruff: noqa: D100, D103

import pytest


class _FakeNativeLighterPublicWebSocketClient:
    def __init__(
        self,
        timeout: float = 10.0,
        base_url: str | None = None,
        network: str | None = None,
    ) -> None:
        self.timeout = timeout
        self.base_url = base_url
        self.network = network
        self.connected = False
        self.closed = False
        self.pings = 0
        self.subscriptions: list[str] = []
        self.unsubscriptions: list[str] = []
        self.market_stats: list[tuple[str, str, list[str] | None, bool]] = []

    async def connect(self) -> None:
        self.connected = True

    async def close(self) -> None:
        self.closed = True

    async def ping(self) -> None:
        self.pings += 1

    async def subscribe(self, channel: str) -> None:
        self.subscriptions.append(channel)

    async def unsubscribe(self, channel: str) -> None:
        self.unsubscriptions.append(channel)

    async def subscribe_orderbook(self, market_id: int) -> None:
        await self.subscribe(f"order_book/{market_id}")

    async def subscribe_ticker(self, market_id: int) -> None:
        await self.subscribe(f"ticker/{market_id}")

    async def subscribe_market_stats(self, market_id: int) -> None:
        await self.subscribe(f"market_stats/{market_id}")

    async def request_market_stats(self, operation, channel, market_ids=None, partial=False):  # noqa: ANN001, ANN201
        self.market_stats.append((operation, channel, market_ids, partial))

    async def subscribe_trades(self, market_id: int) -> None:
        await self.subscribe(f"trade/{market_id}")

    async def subscribe_klines(self, market_id: int, resolution: str) -> None:
        await self.subscribe(f"candle/{market_id}/{resolution}")

    async def subscribe_mark_price_klines(self, market_id: int, resolution: str) -> None:
        await self.subscribe(f"mark_price_candle/{market_id}/{resolution}")

    async def subscribe_spot_market_stats(self, market_id: int) -> None:
        await self.subscribe(f"spot_market_stats/{market_id}")

    async def subscribe_height(self) -> None:
        await self.subscribe("height")

    async def recv(self) -> bytes:
        return b'{"channel":"trade:0","type":"update/trade","trades":[]}'


class _FakeNativeLighterPrivateWebSocketClient:
    def __init__(
        self,
        account_index: int,
        api_key_index: int,
        api_private_key: str,
        timeout: float = 10.0,
        ws_base_url: str | None = None,
        http_base_url: str | None = None,
        network: str | None = None,
    ) -> None:
        self._account_index = account_index
        self.api_key_index = api_key_index
        self.api_private_key = api_private_key
        self.timeout = timeout
        self.ws_base_url = ws_base_url
        self.http_base_url = http_base_url
        self.network = network
        self.connected = False
        self.closed = False
        self.pings = 0
        self.subscriptions: list[tuple[str, str | None]] = []
        self.unsubscriptions: list[str] = []
        self.auths: list[str | None] = []

    def account_index(self) -> int:
        return self._account_index

    def create_auth_token(
        self,
        deadline: int | None = None,
        api_key_index: int | None = None,
    ) -> str:
        return f"token:{deadline}:{api_key_index}"

    async def connect(self) -> None:
        self.connected = True

    async def close(self) -> None:
        self.closed = True

    async def ping(self) -> None:
        self.pings += 1

    async def subscribe(self, channel: str, auth: str | None = None) -> None:
        self.subscriptions.append((channel, auth))

    async def unsubscribe(self, channel: str) -> None:
        self.unsubscriptions.append(channel)

    async def subscribe_authenticated(self, channel: str) -> None:
        await self.subscribe(channel, "generated")

    async def subscribe_account_all(self) -> None:
        await self.subscribe(f"account_all/{self._account_index}")

    async def subscribe_account_market(self, market_id: int) -> None:
        await self.subscribe_authenticated(f"account_market/{market_id}/{self._account_index}")

    async def subscribe_user_stats(self) -> None:
        await self.subscribe(f"user_stats/{self._account_index}")

    async def subscribe_account_tx(self) -> None:
        await self.subscribe_authenticated(f"account_tx/{self._account_index}")

    async def subscribe_account_all_orders(self) -> None:
        await self.subscribe_authenticated(f"account_all_orders/{self._account_index}")

    async def subscribe_pool_data(self) -> None:
        await self.subscribe_authenticated(f"pool_data/{self._account_index}")

    async def subscribe_pool_info(self) -> None:
        await self.subscribe_authenticated(f"pool_info/{self._account_index}")

    async def subscribe_notifications(self) -> None:
        await self.subscribe_authenticated(f"notification/{self._account_index}")

    async def subscribe_account_orders(self, market_id: int) -> None:
        await self.subscribe_authenticated(f"account_orders/{market_id}/{self._account_index}")

    async def subscribe_account_all_trades(self) -> None:
        await self.subscribe(f"account_all_trades/{self._account_index}")

    async def subscribe_account_aggregated_trades(self) -> None:
        await self.subscribe(f"account_aggregated_trades/{self._account_index}")

    async def subscribe_live_points(self) -> None:
        await self.subscribe_authenticated(f"live_points/{self._account_index}")

    async def authenticate(self, auth: str | None = None) -> None:
        self.auths.append(auth)

    async def subscribe_account_all_positions(self) -> None:
        await self.subscribe(f"account_all_positions/{self._account_index}")

    async def subscribe_account_all_assets(self) -> None:
        await self.subscribe_authenticated(f"account_all_assets/{self._account_index}")

    async def subscribe_account_spot_avg_entry_prices(self) -> None:
        await self.subscribe_authenticated(f"account_spot_avg_entry_prices/{self._account_index}")

    async def subscribe_rfq(self) -> None:
        await self.subscribe_authenticated("rfq")

    async def recv(self) -> bytes:
        return b'{"channel":"account_all_orders:42","type":"update/account_all_orders"}'


class _FakeNative:
    LighterPublicWebSocketClient = _FakeNativeLighterPublicWebSocketClient
    LighterPrivateWebSocketClient = _FakeNativeLighterPrivateWebSocketClient


@pytest.mark.asyncio
async def test_lighter_public_ws_wrapper(monkeypatch: pytest.MonkeyPatch) -> None:
    pytest.importorskip("dcex._native")
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)

    async with lighter.public(
        network="testnet",
        timeout=2,
        base_url="wss://example.test/stream",
    ) as ws:
        native_client = ws._native_client
        assert native_client.connected is True
        assert native_client.timeout == 2
        assert native_client.base_url == "wss://example.test/stream"
        assert native_client.network == "testnet"

        await ws.ping()
        await ws.subscribe_trades(0)
        await ws.subscribe_orderbook(1)
        await ws.subscribe_klines(2, "1m")
        event = await ws.recv()

    assert native_client.pings == 1
    assert native_client.subscriptions == ["trade/0", "order_book/1", "candle/2/1m"]
    assert event == {"channel": "trade:0", "type": "update/trade", "trades": []}
    assert native_client.closed is True


@pytest.mark.asyncio
async def test_lighter_market_stats_lists_reach_the_native_client(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Multi-market and partial statistics subscriptions keep their documented options."""
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)
    ws = lighter.public()

    await ws.subscribe_all_market_stats()
    await ws.subscribe_all_spot_market_stats(partial=True)
    await ws.subscribe_market_stats_list([0, "1"], partial=True)
    await ws.unsubscribe_market_stats_list([1])
    await ws.subscribe_spot_market_stats_list([2048])
    await ws.unsubscribe_spot_market_stats_list()

    assert ws._native_client.market_stats == [
        ("subscribe", "market_stats", None, False),
        ("subscribe", "spot_market_stats", None, True),
        ("subscribe", "market_stats", ["0", "1"], True),
        ("unsubscribe", "market_stats", ["1"], False),
        ("subscribe", "spot_market_stats", ["2048"], False),
        ("unsubscribe", "spot_market_stats", None, False),
    ]


@pytest.mark.asyncio
async def test_lighter_robinhood_public_ws_wrapper(monkeypatch: pytest.MonkeyPatch) -> None:
    pytest.importorskip("dcex._native")
    from dcex.lighter import Network
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)

    ws = lighter.public(network=Network.ROBINHOOD)
    native_client = ws._native_client

    assert native_client.base_url is None
    assert native_client.network == "robinhood"


@pytest.mark.asyncio
async def test_lighter_private_ws_wrapper(monkeypatch: pytest.MonkeyPatch) -> None:
    pytest.importorskip("dcex._native")
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)

    async with lighter.private(
        account_index=42,
        api_key_index=7,
        api_private_key="private-key",
        network="testnet",
        timeout=2,
        ws_base_url="wss://example.test/stream",
        http_base_url="https://example.test",
    ) as ws:
        native_client = ws._native_client
        assert native_client.connected is True
        assert native_client.account_index() == 42
        assert native_client.api_key_index == 7
        assert native_client.api_private_key == "private-key"
        assert native_client.timeout == 2
        assert native_client.ws_base_url == "wss://example.test/stream"
        assert native_client.http_base_url == "https://example.test"
        assert native_client.network == "testnet"
        assert ws.account_index() == 42
        assert ws.create_auth_token(deadline=60, api_key_index=7) == "token:60:7"

        await ws.ping()
        await ws.subscribe_account_all()
        await ws.subscribe_account_all_orders()
        await ws.subscribe_account_orders(0)
        event = await ws.recv()

    assert native_client.pings == 1
    assert native_client.subscriptions == [
        ("account_all/42", None),
        ("account_all_orders/42", "generated"),
        ("account_orders/0/42", "generated"),
    ]
    assert event == {"channel": "account_all_orders:42", "type": "update/account_all_orders"}
    assert native_client.closed is True


@pytest.mark.asyncio
async def test_lighter_robinhood_private_ws_wrapper(monkeypatch: pytest.MonkeyPatch) -> None:
    pytest.importorskip("dcex._native")
    from dcex.lighter import Network
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)

    ws = lighter.private(
        account_index=42,
        api_key_index=7,
        api_private_key="private-key",
        network=Network.ROBINHOOD,
    )
    native_client = ws._native_client

    assert native_client.ws_base_url is None
    assert native_client.http_base_url is None
    assert native_client.network == "robinhood"


@pytest.mark.asyncio
async def test_lighter_ws_rejects_unexpected_payload(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    pytest.importorskip("dcex._native")
    from dcex.ws import lighter

    class FakeNativeClient(_FakeNativeLighterPublicWebSocketClient):
        async def recv(self) -> bytes:
            return b'"unexpected"'

    class FakeNative:
        LighterPublicWebSocketClient = FakeNativeClient

    monkeypatch.setattr(lighter, "_native", FakeNative)

    ws = lighter.public()
    with pytest.raises(RuntimeError, match="Unexpected Lighter WebSocket event payload"):
        await ws.recv()


def test_lighter_ws_selects_networks_only_by_name() -> None:
    from dcex.ws import lighter

    with pytest.raises(TypeError):
        lighter.public(testnet=True)  # type: ignore[call-arg]
    with pytest.raises(TypeError):
        lighter.private(1, 2, "key", testnet=True)  # type: ignore[call-arg]


@pytest.mark.asyncio
async def test_lighter_connection_auth_and_new_account_channels(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Connection auth and the two newest account channels reach the native client."""
    from dcex.ws import lighter

    monkeypatch.setattr(lighter, "_native", _FakeNative)
    ws = lighter.private(42, 1, "key")
    await ws.authenticate()
    await ws.authenticate("read-only")
    await ws.subscribe_account_aggregated_trades()
    await ws.subscribe_live_points()
    assert ws._native_client.auths == [None, "read-only"]
    assert ws._native_client.subscriptions == [
        ("account_aggregated_trades/42", None),
        ("live_points/42", "generated"),
    ]
