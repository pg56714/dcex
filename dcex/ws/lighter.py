"""Lighter async WebSocket clients."""

import json
from collections.abc import Sequence
from typing import Any

from .._native_http import load_native
from ..lighter.credentials import LighterCredentials
from ..lighter.network_enums import Network, normalize_network
from ._base import AsyncWebSocketMixin

_native = load_native()


class PublicClient(AsyncWebSocketMixin):
    """Async Lighter public market WebSocket client."""

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Resolve symbols with a ProductTableManager, refreshes included, or a ProductTable."""
        self._native_client.set_product_table(getattr(table, "_native_table", table))

    def __init__(
        self,
        timeout: float = 10.0,
        base_url: str | None = None,
        network: Network | str | None = None,
    ) -> None:
        """Create a Lighter public WebSocket client."""
        self._native_client = _native.LighterPublicWebSocketClient(
            timeout=timeout,
            base_url=base_url,
            network=None if network is None else normalize_network(network).value,
        )

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> None:
        """Send a WebSocket ping frame."""
        await self._native_client.ping()

    async def subscribe(self, channel: str) -> None:
        """Subscribe to a raw Lighter channel."""
        await self._native_client.subscribe(channel)

    async def unsubscribe(self, channel: str) -> None:
        """Unsubscribe from a raw Lighter channel."""
        await self._native_client.unsubscribe(channel)

    async def subscribe_orderbook(self, market_id: int | str) -> None:
        """Subscribe to order book updates for a market."""
        await self._native_client.subscribe_orderbook(market_id)

    async def subscribe_ticker(self, market_id: int | str) -> None:
        """Subscribe to best bid/offer updates for a market."""
        await self._native_client.subscribe_ticker(market_id)

    async def subscribe_market_stats(self, market_id: int | str) -> None:
        """Subscribe to market stats updates for a market."""
        await self._native_client.subscribe_market_stats(market_id)

    async def subscribe_all_market_stats(self, *, partial: bool = False) -> None:
        """Subscribe to stats for all perpetual markets; partial=True sends only changed fields."""
        await self._native_client.request_market_stats("subscribe", "market_stats", None, partial)

    async def subscribe_market_stats_list(
        self, market_ids: Sequence[int | str], *, partial: bool = False
    ) -> None:
        """
        Subscribe to several perpetual markets at once, or add markets to that subscription.

        At most 500 markets; messages are keyed by market ID. With partial=True, updates after
        the snapshot hold only the changed fields. Source:
        https://apidocs.lighter.xyz/docs/websocket-reference#market-stats
        """
        await self._native_client.request_market_stats(
            "subscribe", "market_stats", [str(market) for market in market_ids], partial
        )

    async def unsubscribe_market_stats_list(
        self, market_ids: Sequence[int | str] | None = None
    ) -> None:
        """Remove markets from the perpetual list subscription, or end it when omitted."""
        await self._native_client.request_market_stats(
            "unsubscribe",
            "market_stats",
            None if market_ids is None else [str(market) for market in market_ids],
        )

    async def subscribe_trades(self, market_id: int | str) -> None:
        """Subscribe to trade updates for a market."""
        await self._native_client.subscribe_trades(market_id)

    async def subscribe_klines(self, market_id: int | str, resolution: str) -> None:
        """Subscribe to candlestick updates for a market."""
        await self._native_client.subscribe_klines(market_id, resolution)

    async def subscribe_mark_price_klines(self, market_id: int | str, resolution: str) -> None:
        """Subscribe to mark price candlestick updates for a market."""
        await self._native_client.subscribe_mark_price_klines(market_id, resolution)

    async def subscribe_spot_market_stats(self, market_id: int | str) -> None:
        """Subscribe to spot market stats updates for a market."""
        await self._native_client.subscribe_spot_market_stats(market_id)

    async def subscribe_all_spot_market_stats(self, *, partial: bool = False) -> None:
        """Subscribe to stats for all spot markets; partial=True sends only changed fields."""
        await self._native_client.request_market_stats(
            "subscribe", "spot_market_stats", None, partial
        )

    async def subscribe_spot_market_stats_list(
        self, market_ids: Sequence[int | str], *, partial: bool = False
    ) -> None:
        """
        Subscribe to several spot markets at once, or add markets to that subscription.

        At most 500 markets; messages are keyed by market ID. With partial=True, updates after
        the snapshot hold only the changed fields. Source:
        https://apidocs.lighter.xyz/docs/websocket-reference#market-stats
        """
        await self._native_client.request_market_stats(
            "subscribe", "spot_market_stats", [str(market) for market in market_ids], partial
        )

    async def unsubscribe_spot_market_stats_list(
        self, market_ids: Sequence[int | str] | None = None
    ) -> None:
        """Remove markets from the spot list subscription, or end it when omitted."""
        await self._native_client.request_market_stats(
            "unsubscribe",
            "spot_market_stats",
            None if market_ids is None else [str(market) for market in market_ids],
        )

    async def subscribe_bo_market_stats(self, market_id: int | str) -> None:
        """Subscribe to one binary options market's stats (market_stats excludes them)."""
        await self.subscribe(f"bo_market_stats/{market_id}")

    async def subscribe_all_bo_market_stats(self) -> None:
        """Subscribe to every binary options market's stats, keyed by market ID."""
        await self.subscribe("bo_market_stats/all")

    async def subscribe_up_down_candles(self, symbol: str, duration: str, resolution: str) -> None:
        """Subscribe to an Up/Down series' underlying-price candles (resolution 1s or 30s)."""
        await self.subscribe(f"up_down_candle/{symbol}/{duration}/{resolution}")

    async def subscribe_height(self) -> None:
        """Subscribe to blockchain height updates."""
        await self._native_client.subscribe_height()

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event."""
        body = await self._native_client.recv()
        event = json.loads(bytes(body))
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected Lighter WebSocket event payload: {event!r}")


class PrivateClient(AsyncWebSocketMixin):
    """Async Lighter private user WebSocket client."""

    def __init__(
        self,
        account_index: int,
        api_key_index: int,
        api_private_key: str,
        timeout: float = 10.0,
        ws_base_url: str | None = None,
        http_base_url: str | None = None,
        network: Network | str | None = None,
    ) -> None:
        """Create a Lighter private WebSocket client."""
        self._native_client = _native.LighterPrivateWebSocketClient(
            account_index=account_index,
            api_key_index=api_key_index,
            api_private_key=api_private_key,
            timeout=timeout,
            ws_base_url=ws_base_url,
            http_base_url=http_base_url,
            network=None if network is None else normalize_network(network).value,
        )

    @classmethod
    def from_env(
        cls,
        network: Network | str = Network.MAINNET,
        *,
        timeout: float = 10.0,
    ) -> "PrivateClient":
        """Create a private WebSocket client from network-scoped credentials."""
        resolved_network = normalize_network(network)
        credentials = LighterCredentials.from_env(resolved_network)
        return cls(
            account_index=credentials.account_index,
            api_key_index=credentials.api_key_index,
            api_private_key=credentials.api_private_key,
            network=resolved_network,
            timeout=timeout,
        )

    def account_index(self) -> int:
        """Return the account index."""
        return int(self._native_client.account_index())

    def create_auth_token(
        self,
        deadline: int | None = None,
        api_key_index: int | None = None,
    ) -> str:
        """Create a Lighter auth token."""
        return str(self._native_client.create_auth_token(deadline, api_key_index))

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def send_tx(self, request_id: str, tx_type: int, tx_info: str) -> None:
        """
        Send a signed transaction from a REST client's sign_* method.

        Read the acknowledgement with recv. A timeout is not a rejection: check
        the signed transaction hash before retrying. This method does not allocate
        nonces; coordinate nonce allocation across all transports for the API key.
        """
        await self._native_client.send_tx(request_id, tx_type, tx_info)

    async def send_tx_batch(
        self, request_id: str, tx_types: list[int], tx_infos: list[str]
    ) -> None:
        """Send 1..15 signed transactions, retaining nonce order and signatures."""
        await self._native_client.send_tx_batch(request_id, tx_types, tx_infos)

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> None:
        """Send a WebSocket ping frame."""
        await self._native_client.ping()

    async def authenticate(self, auth: str | None = None) -> None:
        """
        Authenticate the open connection with a token, generated when omitted.

        The connection then counts against the account's WebSocket limits instead of the
        public ones (mainnet only). Private channels still send their own token.
        """
        await self._native_client.authenticate(auth)

    async def subscribe(self, channel: str, auth: str | None = None) -> None:
        """Subscribe to a raw Lighter channel."""
        await self._native_client.subscribe(channel, auth)

    async def unsubscribe(self, channel: str) -> None:
        """Unsubscribe from a raw Lighter channel."""
        await self._native_client.unsubscribe(channel)

    async def subscribe_authenticated(self, channel: str) -> None:
        """Subscribe to a raw Lighter channel with generated auth."""
        await self._native_client.subscribe_authenticated(channel)

    async def subscribe_account_all(self) -> None:
        """Subscribe to account-wide updates."""
        await self._native_client.subscribe_account_all()

    async def subscribe_account_market(self, market_id: int) -> None:
        """Subscribe to authenticated account market updates."""
        await self._native_client.subscribe_account_market(market_id)

    async def subscribe_user_stats(self) -> None:
        """Subscribe to account stats updates."""
        await self._native_client.subscribe_user_stats()

    async def subscribe_account_tx(self) -> None:
        """Subscribe to authenticated account transaction updates."""
        await self._native_client.subscribe_account_tx()

    async def subscribe_account_all_orders(self) -> None:
        """Subscribe to authenticated all-order updates."""
        await self._native_client.subscribe_account_all_orders()

    async def subscribe_pool_data(self) -> None:
        """Subscribe to authenticated pool data updates."""
        await self._native_client.subscribe_pool_data()

    async def subscribe_pool_info(self) -> None:
        """Subscribe to authenticated pool info updates."""
        await self._native_client.subscribe_pool_info()

    async def subscribe_notifications(self) -> None:
        """Subscribe to authenticated notification updates."""
        await self._native_client.subscribe_notifications()

    async def subscribe_account_orders(self, market_id: int) -> None:
        """Subscribe to authenticated account order updates for a market."""
        await self._native_client.subscribe_account_orders(market_id)

    async def subscribe_account_all_trades(self) -> None:
        """Subscribe to account trade updates."""
        await self._native_client.subscribe_account_all_trades()

    async def subscribe_account_aggregated_trades(self) -> None:
        """Subscribe to fills grouped by order; entries are cumulative, not deltas."""
        await self._native_client.subscribe_account_aggregated_trades()

    async def subscribe_live_points(self) -> None:
        """Subscribe to the account's total live points (Robinhood Chain only)."""
        await self._native_client.subscribe_live_points()

    async def subscribe_account_all_positions(self) -> None:
        """Subscribe to account position updates."""
        await self._native_client.subscribe_account_all_positions()

    async def subscribe_account_all_assets(self) -> None:
        """Subscribe to authenticated account asset updates."""
        await self._native_client.subscribe_account_all_assets()

    async def subscribe_account_spot_avg_entry_prices(self) -> None:
        """Subscribe to authenticated account spot average entry price updates."""
        await self._native_client.subscribe_account_spot_avg_entry_prices()

    async def subscribe_rfq(self) -> None:
        """Subscribe to authenticated RFQ updates."""
        await self._native_client.subscribe_rfq()

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event."""
        body = await self._native_client.recv()
        event = json.loads(bytes(body))
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected Lighter WebSocket event payload: {event!r}")


def public(
    timeout: float = 10.0,
    base_url: str | None = None,
    network: Network | str | None = None,
) -> PublicClient:
    """Create an async Lighter public market WebSocket client."""
    return PublicClient(timeout=timeout, base_url=base_url, network=network)


def private(
    account_index: int,
    api_key_index: int,
    api_private_key: str,
    timeout: float = 10.0,
    ws_base_url: str | None = None,
    http_base_url: str | None = None,
    network: Network | str | None = None,
) -> PrivateClient:
    """Create an async Lighter private user WebSocket client."""
    return PrivateClient(
        account_index=account_index,
        api_key_index=api_key_index,
        api_private_key=api_private_key,
        timeout=timeout,
        ws_base_url=ws_base_url,
        http_base_url=http_base_url,
        network=network,
    )


def private_from_env(
    network: Network | str = Network.MAINNET,
    *,
    timeout: float = 10.0,
) -> PrivateClient:
    """Create a private WebSocket client from network-scoped credentials."""
    return PrivateClient.from_env(network=network, timeout=timeout)


__all__ = ["PrivateClient", "PublicClient", "private", "private_from_env", "public"]
