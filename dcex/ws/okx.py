"""OKX async WebSocket clients."""

import json
from typing import Any

from .._native_http import load_native
from ._base import AsyncWebSocketMixin

_native = load_native()


class PublicClient(AsyncWebSocketMixin):
    """Async OKX public market WebSocket client."""

    def __init__(self, timeout: float = 10.0, base_url: str | None = None) -> None:
        """Create an OKX public WebSocket client."""
        self._native_client = _native.OkxPublicWebSocketClient(
            timeout=timeout,
            base_url=base_url,
        )

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def subscribe_args(self, args: list[dict[str, str]]) -> None:
        """Subscribe using complete native channel arguments, including algoId and extraParams."""
        await self._native_client.subscription_args("subscribe", json.dumps(args))

    async def unsubscribe_args(self, args: list[dict[str, str]]) -> None:
        """Unsubscribe using the exact native arguments used for subscription."""
        await self._native_client.subscription_args("unsubscribe", json.dumps(args))

    async def subscribe_channel(
        self,
        channel: str,
        product_symbol: str | None = None,
        *,
        inst_type: str | None = None,
        inst_family: str | None = None,
        sprd_id: str | None = None,
    ) -> None:
        """
        Subscribe to an OKX public channel.

        ``inst_type`` / ``inst_family`` are sent as ``instType`` / ``instFamily`` for
        channels such as ``instruments``, ``liquidation-orders``, ``adl-warning``,
        ``opt-summary``, ``estimated-price`` and ``option-trades``. ``sprd_id`` is
        sent as ``sprdId`` for spread channels (``sprd-books5``, ``sprd-tickers``...).
        """
        if inst_type is None and inst_family is None and sprd_id is None:
            await self._native_client.subscribe_channel(channel, product_symbol)
        elif sprd_id is None:
            await self._native_client.subscribe_channel(
                channel, product_symbol, inst_type, inst_family
            )
        else:
            await self._native_client.subscribe_channel(
                channel, product_symbol, inst_type, inst_family, sprd_id=sprd_id
            )

    async def unsubscribe_channel(
        self,
        channel: str,
        product_symbol: str | None = None,
        *,
        inst_type: str | None = None,
        inst_family: str | None = None,
        sprd_id: str | None = None,
    ) -> None:
        """Unsubscribe from an OKX public channel."""
        if inst_type is None and inst_family is None and sprd_id is None:
            await self._native_client.unsubscribe_channel(channel, product_symbol)
        elif sprd_id is None:
            await self._native_client.unsubscribe_channel(
                channel, product_symbol, inst_type, inst_family
            )
        else:
            await self._native_client.unsubscribe_channel(
                channel, product_symbol, inst_type, inst_family, sprd_id=sprd_id
            )

    async def subscribe_trades(self, product_symbol: str) -> None:
        """Subscribe to trade events for a product."""
        await self._native_client.subscribe_trades(product_symbol)

    async def subscribe_ticker(self, product_symbol: str) -> None:
        """Subscribe to ticker events for a product."""
        await self._native_client.subscribe_ticker(product_symbol)

    async def subscribe_orderbook(self, product_symbol: str) -> None:
        """Subscribe to order book events for a product."""
        await self._native_client.subscribe_orderbook(product_symbol)

    async def subscribe_orderbook5(self, product_symbol: str) -> None:
        """Subscribe to five-level order book events for a product."""
        await self._native_client.subscribe_orderbook5(product_symbol)

    async def subscribe_klines(self, product_symbol: str, interval: str) -> None:
        """Subscribe to kline events for a product."""
        await self._native_client.subscribe_klines(product_symbol, interval)

    async def ping(self) -> None:
        """Send OKX's text ping; OKX closes connections idle for 30 seconds."""
        await self._native_client.ping()

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event, skipping the text ``pong`` reply."""
        while True:
            body = bytes(await self._native_client.recv())
            if body.strip() != b"pong":
                break
        event = json.loads(body)
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected OKX WebSocket event payload: {event!r}")


class PrivateClient(AsyncWebSocketMixin):
    """Async OKX private WebSocket client."""

    def __init__(
        self,
        api_key: str,
        api_secret: str,
        passphrase: str,
        timeout: float = 10.0,
        base_url: str | None = None,
    ) -> None:
        """Create an OKX private WebSocket client."""
        self._native_client = _native.OkxPrivateWebSocketClient(
            api_key=api_key,
            api_secret=api_secret,
            passphrase=passphrase,
            timeout=timeout,
            base_url=base_url,
        )

    async def connect(self) -> None:
        """Open the WebSocket connection and login."""
        await self._native_client.connect()

    async def login(self) -> None:
        """Send the OKX login operation."""
        await self._native_client.login()

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def send_operation(
        self,
        request_id: str,
        operation: str,
        args: list[dict[str, Any]],
        *,
        exp_time: int | None = None,
        all_symbols: bool = False,
    ) -> None:
        """
        Send an OKX order, amend, cancel or spread trading operation.

        Arguments use native OKX names and symbols; prices and quantities are decimal strings.
        Call recv() and inspect the acknowledgement, including each per-order sCode.
        Mass cancellations require an instrument family/spread or all_symbols=True.
        """
        await self._native_client.send_operation(
            request_id, operation, json.dumps(args), exp_time, all_symbols
        )

    async def subscribe_args(self, args: list[dict[str, str]]) -> None:
        """Subscribe using complete native channel arguments, including algoId and extraParams."""
        await self._native_client.subscription_args("subscribe", json.dumps(args))

    async def unsubscribe_args(self, args: list[dict[str, str]]) -> None:
        """Unsubscribe using the exact native arguments used for subscription."""
        await self._native_client.subscription_args("unsubscribe", json.dumps(args))

    async def subscribe_channel(
        self,
        channel: str,
        inst_type: str | None = None,
        inst_id: str | None = None,
        ccy: str | None = None,
        *,
        inst_family: str | None = None,
        sprd_id: str | None = None,
    ) -> None:
        """
        Subscribe to an OKX private channel.

        ``inst_family`` is sent as ``instFamily`` (e.g. ``orders``, ``positions``,
        ``orders-algo``); ``sprd_id`` as ``sprdId`` (``sprd-orders``, ``sprd-trades``).
        """
        if inst_family is None and sprd_id is None:
            await self._native_client.subscribe_channel(channel, inst_type, inst_id, ccy)
        elif sprd_id is None:
            await self._native_client.subscribe_channel(
                channel, inst_type, inst_id, ccy, inst_family
            )
        else:
            await self._native_client.subscribe_channel(
                channel, inst_type, inst_id, ccy, inst_family, sprd_id=sprd_id
            )

    async def unsubscribe_channel(
        self,
        channel: str,
        inst_type: str | None = None,
        inst_id: str | None = None,
        ccy: str | None = None,
        *,
        inst_family: str | None = None,
        sprd_id: str | None = None,
    ) -> None:
        """Unsubscribe from an OKX private channel."""
        if inst_family is None and sprd_id is None:
            await self._native_client.unsubscribe_channel(channel, inst_type, inst_id, ccy)
        elif sprd_id is None:
            await self._native_client.unsubscribe_channel(
                channel, inst_type, inst_id, ccy, inst_family
            )
        else:
            await self._native_client.unsubscribe_channel(
                channel, inst_type, inst_id, ccy, inst_family, sprd_id=sprd_id
            )

    async def subscribe_orders(
        self,
        inst_type: str | None = None,
        inst_id: str | None = None,
        *,
        inst_family: str | None = None,
    ) -> None:
        """
        Subscribe to order update events.

        ``inst_family`` filters by ``instFamily`` (FUTURES/SWAP/OPTION); ``inst_type``
        defaults to ``ANY`` when omitted.
        """
        if inst_family is None:
            await self._native_client.subscribe_orders(inst_type, inst_id)
        else:
            await self._native_client.subscribe_orders(inst_type, inst_id, inst_family)

    async def subscribe_account(self, ccy: str | None = None) -> None:
        """Subscribe to account balance events."""
        await self._native_client.subscribe_account(ccy)

    async def subscribe_positions(self, inst_type: str | None = None) -> None:
        """Subscribe to position update events."""
        await self._native_client.subscribe_positions(inst_type)

    def is_logged_in(self) -> bool:
        """Return whether login has been acknowledged."""
        return bool(self._native_client.is_logged_in())

    async def ping(self) -> None:
        """Send OKX's text ping; OKX closes connections idle for 30 seconds."""
        await self._native_client.ping()

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event, skipping the text ``pong`` reply."""
        while True:
            body = bytes(await self._native_client.recv())
            if body.strip() != b"pong":
                break
        event = json.loads(body)
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected OKX WebSocket event payload: {event!r}")


def public(timeout: float = 10.0, base_url: str | None = None) -> PublicClient:
    """Create an async OKX public market WebSocket client."""
    return PublicClient(timeout=timeout, base_url=base_url)


def private(
    api_key: str,
    api_secret: str,
    passphrase: str,
    timeout: float = 10.0,
    base_url: str | None = None,
) -> PrivateClient:
    """Create an async OKX private WebSocket client."""
    return PrivateClient(
        api_key=api_key,
        api_secret=api_secret,
        passphrase=passphrase,
        timeout=timeout,
        base_url=base_url,
    )


__all__ = ["PrivateClient", "PublicClient", "private", "public"]
