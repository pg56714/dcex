"""Kraken async WebSocket clients."""

import json
from typing import Any

from dcex._input_codec import encode_json
from dcex._input_validation import normalize_endpoint

from .._native_http import load_native
from ._base import AsyncWebSocketMixin

_native = load_native()


class PublicClient(AsyncWebSocketMixin):
    """Async Kraken Spot public market WebSocket client."""

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Use exact canonical/native symbols from a native ProductTable."""
        self._native_client.set_product_table(table)

    def __init__(self, timeout: float = 10.0, base_url: str | None = None) -> None:
        """Create a Kraken public WebSocket client."""
        self._native_client = _native.KrakenPublicWebSocketClient(
            timeout=timeout,
            base_url=base_url,
        )

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application-level ping."""
        return int(await self._native_client.ping())

    async def subscribe_channel(self, channel: str, product_symbols: list[str]) -> int:
        """Subscribe to a Kraken public channel."""
        return int(await self._native_client.subscribe_channel(channel, product_symbols))

    async def unsubscribe_channel(self, channel: str, product_symbols: list[str]) -> int:
        """Unsubscribe from a Kraken public channel."""
        return int(await self._native_client.unsubscribe_channel(channel, product_symbols))

    async def subscribe_ticker(
        self,
        product_symbol: str,
        event_trigger: str = "trades",
        snapshot: bool = True,
    ) -> int:
        """Subscribe to ticker events for a product."""
        return int(
            await self._native_client.subscribe_ticker(product_symbol, event_trigger, snapshot)
        )

    async def subscribe_trades(self, product_symbol: str, snapshot: bool = False) -> int:
        """Subscribe to trade events for a product."""
        return int(await self._native_client.subscribe_trades(product_symbol, snapshot))

    async def subscribe_orderbook(
        self, product_symbol: str, depth: int = 10, snapshot: bool = True
    ) -> int:
        """Subscribe to order book events for a product."""
        return int(await self._native_client.subscribe_orderbook(product_symbol, depth, snapshot))

    async def subscribe_klines(
        self, product_symbol: str, interval: int = 1, snapshot: bool = True
    ) -> int:
        """Subscribe to OHLC candle events for a product."""
        return int(await self._native_client.subscribe_klines(product_symbol, interval, snapshot))

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event."""
        body = await self._native_client.recv()
        event = json.loads(bytes(body))
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected Kraken WebSocket event payload: {event!r}")


class PrivateClient(AsyncWebSocketMixin):
    """Async Kraken private WebSocket client."""

    def __init__(
        self,
        api_key: str,
        api_secret: str,
        timeout: float = 10.0,
        spot_http_base_url: str | None = None,
        ws_base_url: str | None = None,
    ) -> None:
        """Create a Kraken private WebSocket client."""
        self._native_client = _native.KrakenPrivateWebSocketClient(
            api_key=api_key,
            api_secret=api_secret,
            timeout=timeout,
            spot_http_base_url=spot_http_base_url,
            ws_base_url=ws_base_url,
        )

    async def connect(self) -> str:
        """Fetch a token and open the WebSocket connection."""
        return str(await self._native_client.connect())

    async def fetch_token(self) -> str:
        """Fetch and store a Kraken WebSocket token."""
        return str(await self._native_client.fetch_token())

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application-level ping."""
        return int(await self._native_client.ping())

    async def subscribe_balances(
        self,
        snapshot: bool = True,
        rebased: bool = True,
        users: str | None = None,
    ) -> int:
        """Subscribe to balance update events."""
        return int(await self._native_client.subscribe_balances(snapshot, rebased, users))

    async def unsubscribe_balances(self) -> int:
        """Unsubscribe from balance update events."""
        return int(await self._native_client.unsubscribe_balances())

    async def subscribe_executions(
        self,
        snap_orders: bool = True,
        snap_trades: bool = False,
        order_status: bool = True,
        rebased: bool = True,
        ratecounter: bool = False,
        users: str | None = None,
    ) -> int:
        """Subscribe to order status and execution events."""
        return int(
            await self._native_client.subscribe_executions(
                snap_orders,
                snap_trades,
                order_status,
                rebased,
                ratecounter,
                users,
            )
        )

    async def unsubscribe_executions(self) -> int:
        """Unsubscribe from order status and execution events."""
        return int(await self._native_client.unsubscribe_executions())

    def token(self) -> str | None:
        """Return the current WebSocket token if one has been fetched."""
        token = self._native_client.token()
        return str(token) if token is not None else None

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode one WebSocket event."""
        body = await self._native_client.recv()
        event = json.loads(bytes(body))
        if isinstance(event, dict | list):
            return event
        raise RuntimeError(f"Unexpected Kraken WebSocket event payload: {event!r}")

    async def trade_request(self, method: str, params: dict[str, Any]) -> int:
        """Send a Spot v2 trade request using native JSON fields; correlate recv() by req_id."""
        return int(await self._native_client.trade_request(method, json.dumps(params)))

    async def add_order(self, params: dict[str, Any]) -> int:
        """Send add_order; numeric order fields must be JSON numbers and symbols use BTC/USD."""
        return await self.trade_request("add_order", params)

    async def amend_order(self, params: dict[str, Any]) -> int:
        """Send amend_order; numeric order fields must be JSON numbers and symbols use BTC/USD."""
        return await self.trade_request("amend_order", params)

    async def edit_order(self, params: dict[str, Any]) -> int:
        """
        Send edit_order by order_id and symbol; Kraken replaces the order under a new id.

        Kraken stops edit_order on 2027-02-01; use amend_order.
        """
        return await self.trade_request("edit_order", params)

    async def cancel_order(self, params: dict[str, Any]) -> int:
        """Send cancel_order; numeric order fields must be JSON numbers and symbols use BTC/USD."""
        return await self.trade_request("cancel_order", params)

    async def batch_add(self, params: dict[str, Any]) -> int:
        """Send batch_add; numeric order fields must be JSON numbers and symbols use BTC/USD."""
        return await self.trade_request("batch_add", params)

    async def batch_cancel(self, params: dict[str, Any]) -> int:
        """Send batch_cancel; numeric order fields must be JSON numbers and symbols use BTC/USD."""
        return await self.trade_request("batch_cancel", params)

    async def add_group(self, params: dict[str, Any]) -> int:
        """
        Send add_group: an ``oco``, ``oto`` or ``bracket`` order group.

        Pass ``group_type``, ``orders`` and, except for ``oco``, ``primary_order``. Every order
        uses the same symbol and quantity. Kraken rejects the whole group if one order fails.
        """
        return await self.trade_request("add_group", params)

    async def cancel_group(self, group_id: str) -> int:
        """Cancel the orders of one group and close it."""
        return await self.trade_request("cancel_group", {"group_id": group_id})

    async def cancel_all(self) -> int:
        """Cancel all open Spot orders."""
        return await self.trade_request("cancel_all", {})

    async def cancel_after(self, timeout: int) -> int:  # noqa: ASYNC109 - exchange cancel timer
        """Set the dead man's switch (cancel_all_orders_after) below 86400 s; 0 disables it."""
        return await self.trade_request("cancel_all_orders_after", {"timeout": timeout})


def public(timeout: float = 10.0, base_url: str | None = None) -> PublicClient:
    """Create an async Kraken Spot public market WebSocket client."""
    return PublicClient(timeout=timeout, base_url=base_url)


def private(
    api_key: str,
    api_secret: str,
    timeout: float = 10.0,
    spot_http_base_url: str | None = None,
    ws_base_url: str | None = None,
) -> PrivateClient:
    """Create an async Kraken private WebSocket client."""
    return PrivateClient(
        api_key=api_key,
        api_secret=api_secret,
        timeout=timeout,
        spot_http_base_url=spot_http_base_url,
        ws_base_url=ws_base_url,
    )


__all__ = ["PrivateClient", "PublicClient", "private", "public"]


class FuturesPublicClient(AsyncWebSocketMixin):
    """
    Kraken Derivatives WebSocket v1 streaming (wss://futures.kraken.com/ws/v1).

    Deprecated by Kraken; it stops working on 2027-03-01. Use UnifiedPublicClient. Ping every
    60 seconds and resubscribe after reconnect.
    """

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Use exact canonical/native symbols from a native ProductTable."""
        self._native_client.set_product_table(table)

    def __init__(self, timeout: float = 10.0, base_url: str | None = None) -> None:
        """Create a public derivatives stream client."""
        self._native_client = _native.KrakenFuturesWebSocketClient(
            timeout=timeout, base_url=base_url
        )

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the connection."""
        await self._native_client.close()

    async def ping(self) -> None:
        """Send a WebSocket ping frame."""
        await self._native_client.ping()

    async def subscribe(self, feed: str, product_ids: list[str] | None = None) -> None:
        """
        Subscribe; canonical SWAP symbols map to PF_ contracts, other contracts use native IDs.
        """
        await self._native_client.subscribe(feed, product_ids)

    async def unsubscribe(self, feed: str, product_ids: list[str] | None = None) -> None:
        """Remove a feed subscription."""
        await self._native_client.unsubscribe(feed, product_ids)

    async def recv(self) -> dict[str, Any]:
        """Receive one event, including subscription errors and sequence fields unchanged."""
        event = json.loads(bytes(await self._native_client.recv()))
        if not isinstance(event, dict):
            raise TypeError("Unexpected Kraken futures event")
        return event

    async def subscribe_orderbook(self, product_ids: list[str]) -> None:
        """Subscribe to the book feed."""
        await self.subscribe("book", product_ids)

    async def subscribe_ticker(self, product_ids: list[str]) -> None:
        """Subscribe to the ticker feed."""
        await self.subscribe("ticker", product_ids)

    async def subscribe_ticker_lite(self, product_ids: list[str]) -> None:
        """Subscribe to the ticker_lite feed."""
        await self.subscribe("ticker_lite", product_ids)

    async def subscribe_trades(self, product_ids: list[str]) -> None:
        """Subscribe to the trade feed."""
        await self.subscribe("trade", product_ids)

    async def subscribe_heartbeat(self) -> None:
        """Subscribe to exchange heartbeat events."""
        await self.subscribe("heartbeat")


class FuturesPrivateClient(FuturesPublicClient):
    """
    Kraken Derivatives WebSocket v1 account streams with signed-challenge authentication.

    Deprecated by Kraken; it stops working on 2027-03-01. Use UnifiedPrivateClient, which
    also places orders and takes a Kraken API key instead of a Derivatives API key.
    """

    def __init__(
        self, api_key: str, api_secret: str, timeout: float = 10.0, base_url: str | None = None
    ) -> None:
        """Create a private derivatives client with a Base64 API secret."""
        self._native_client = _native.KrakenFuturesWebSocketClient(
            timeout=timeout, base_url=base_url, api_key=api_key, api_secret=api_secret
        )

    async def subscribe_fills(self, product_ids: list[str] | None = None) -> None:
        """Subscribe to executions, optionally filtered by contract."""
        await self.subscribe("fills", product_ids)

    async def subscribe_open_orders(self) -> None:
        """Subscribe to the open_orders account feed."""
        await self.subscribe("open_orders")

    async def subscribe_open_orders_verbose(self) -> None:
        """Subscribe to the open_orders_verbose account feed."""
        await self.subscribe("open_orders_verbose")

    async def subscribe_positions(self) -> None:
        """Subscribe to the open_position account feed."""
        await self.subscribe("open_position")

    async def subscribe_balances(self) -> None:
        """Subscribe to the balances account feed."""
        await self.subscribe("balances")

    async def subscribe_account_log(self) -> None:
        """Subscribe to the account_log account feed."""
        await self.subscribe("account_log")

    async def subscribe_notifications(self) -> None:
        """Subscribe to the notifications account feed."""
        await self.subscribe("notifications")


UNIFIED_PUBLIC_URL = "wss://uws.kraken.com/v2/public"


class UnifiedPublicClient(AsyncWebSocketMixin):
    """
    Kraken Unified WebSocket market data for Derivatives (``asset_class`` derivatives).

    Replaces FuturesPublicClient: Kraken stops the Derivatives WebSocket v1 on 2027-03-01.
    Symbols are native ids such as PF_XBTUSD; without a product table BASE-QUOTE-SWAP maps to
    PF_. Each subscribe returns its req_id and Kraken acknowledges every symbol separately.
    Once any channel is subscribed, Kraken sends a heartbeat about once a second when nothing
    else arrives; ping is optional. Resubscribe after reconnecting.
    """

    def __init__(self, timeout: float = 10.0, base_url: str | None = None) -> None:
        """Create a client for wss://uws.kraken.com/v2/public unless base_url is given."""
        self._native_client = _native.KrakenUnifiedPublicWebSocketClient(
            timeout=timeout, base_url=base_url
        )

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Use exact canonical/native symbols from a native ProductTable."""
        self._native_client.set_product_table(table)

    async def connect(self) -> None:
        """Open the WebSocket connection."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application ping; Kraken answers pong with the same req_id."""
        return int(await self._native_client.ping())

    async def subscribe_ticker(self, product_symbols: list[str], snapshot: bool = True) -> int:
        """Subscribe to level 1 data: best bid/offer and the last trade."""
        return int(await self._native_client.subscribe_ticker(product_symbols, snapshot))

    async def unsubscribe_ticker(self, product_symbols: list[str]) -> int:
        """Unsubscribe from ticker."""
        return int(await self._native_client.unsubscribe_ticker(product_symbols))

    async def subscribe_orderbook(
        self, product_symbols: list[str], depth: int = 10, snapshot: bool = True
    ) -> int:
        """Subscribe to the book at depth 10, 25, 100, 500 or 1000; updates carry a CRC32."""
        return int(await self._native_client.subscribe_orderbook(product_symbols, depth, snapshot))

    async def unsubscribe_orderbook(self, product_symbols: list[str], depth: int = 10) -> int:
        """Unsubscribe from the book at the depth it was subscribed with."""
        return int(await self._native_client.unsubscribe_orderbook(product_symbols, depth))

    async def subscribe_trades(self, product_symbols: list[str], snapshot: bool = False) -> int:
        """Subscribe to trades; Kraken sends no snapshot unless snapshot is True."""
        return int(await self._native_client.subscribe_trades(product_symbols, snapshot))

    async def unsubscribe_trades(self, product_symbols: list[str]) -> int:
        """Unsubscribe from trades."""
        return int(await self._native_client.unsubscribe_trades(product_symbols))

    async def subscribe_klines(
        self,
        product_symbols: list[str],
        interval: int = 1,
        tick_type: str = "trade",
        snapshot: bool = True,
    ) -> int:
        """Subscribe to OHLC candles in minutes; tick_type is trade, mark or spot."""
        return int(
            await self._native_client.subscribe_klines(
                product_symbols, interval, tick_type, snapshot
            )
        )

    async def unsubscribe_klines(self, product_symbols: list[str], interval: int = 1) -> int:
        """Unsubscribe from OHLC candles of one interval."""
        return int(await self._native_client.unsubscribe_klines(product_symbols, interval))

    async def subscribe_instruments(self, snapshot: bool = True) -> int:
        """Subscribe to derivatives reference data, the source of valid symbols."""
        return int(await self._native_client.subscribe_instruments(snapshot))

    async def unsubscribe_instruments(self) -> int:
        """Unsubscribe from instrument reference data."""
        return int(await self._native_client.unsubscribe_instruments())

    async def subscribe_rfqs(self, snapshot: bool = True) -> int:
        """Subscribe to every open options request for quote (read-only)."""
        return int(await self._native_client.subscribe_rfqs(snapshot))

    async def unsubscribe_rfqs(self) -> int:
        """Unsubscribe from options requests for quote."""
        return int(await self._native_client.unsubscribe_rfqs())

    async def recv(self) -> dict[str, Any]:
        """Receive one acknowledgement, heartbeat, status or channel event unchanged."""
        event = json.loads(bytes(await self._native_client.recv()))
        if not isinstance(event, dict):
            raise TypeError("Unexpected Kraken Unified WebSocket event")
        return event


class UnifiedPrivateClient(AsyncWebSocketMixin):
    """
    Kraken Unified WebSocket account channels and order entry for Derivatives.

    Replaces FuturesPrivateClient. Use a Kraken API key with the Access WebSocket API
    permission, not a Derivatives API key: connect() requests a fresh GetWebSocketsToken token
    and every request carries it. Requests return their req_id; a successful send does not mean
    Kraken accepted an order, so read the response and the executions stream with recv().
    """

    def __init__(
        self,
        api_key: str,
        api_secret: str,
        timeout: float = 10.0,
        spot_http_base_url: str | None = None,
        ws_base_url: str | None = None,
    ) -> None:
        """Create a client for wss://uws.kraken.com/v2/private unless ws_base_url is given."""
        self._native_client = _native.KrakenUnifiedPrivateWebSocketClient(
            api_key=api_key,
            api_secret=api_secret,
            timeout=timeout,
            spot_http_base_url=spot_http_base_url,
            ws_base_url=ws_base_url,
        )

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Use exact canonical/native symbols from a native ProductTable."""
        self._native_client.set_product_table(table)

    async def connect(self) -> str:
        """Fetch a fresh token and open the connection; returns the token."""
        return str(await self._native_client.connect())

    async def fetch_token(self) -> str:
        """Fetch and store a new GetWebSocketsToken token."""
        return str(await self._native_client.fetch_token())

    def token(self) -> str | None:
        """Return the current token, if one has been fetched."""
        token = self._native_client.token()
        return str(token) if token is not None else None

    async def close(self) -> None:
        """Close the WebSocket connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application ping; Kraken answers pong with the same req_id."""
        return int(await self._native_client.ping())

    async def subscribe_executions(
        self,
        snap_orders: bool = True,
        snap_trades: bool = False,
        order_status: bool = True,
        ratecounter: bool = False,
    ) -> int:
        """Subscribe to order acknowledgements, fills and amends (v1 open_orders and fills)."""
        return int(
            await self._native_client.subscribe_executions(
                snap_orders, snap_trades, order_status, ratecounter
            )
        )

    async def unsubscribe_executions(self) -> int:
        """Unsubscribe from executions."""
        return int(await self._native_client.unsubscribe_executions())

    async def subscribe_balances(self, snapshot: bool = True) -> int:
        """Subscribe to asset balances and ledger transactions across every asset class."""
        return int(await self._native_client.subscribe_balances(snapshot))

    async def unsubscribe_balances(self) -> int:
        """Unsubscribe from balances."""
        return int(await self._native_client.unsubscribe_balances())

    async def subscribe_ledgers(self) -> int:
        """Subscribe to new ledger entries; no snapshot, recover sequence gaps over REST."""
        return int(await self._native_client.subscribe_ledgers())

    async def unsubscribe_ledgers(self) -> int:
        """Unsubscribe from ledgers."""
        return int(await self._native_client.unsubscribe_ledgers())

    async def subscribe_margin(self) -> int:
        """Subscribe to the margin state of the derivatives wallets."""
        return int(await self._native_client.subscribe_margin())

    async def unsubscribe_margin(self) -> int:
        """Unsubscribe from margin."""
        return int(await self._native_client.unsubscribe_margin())

    async def subscribe_positions(
        self, snapshot: bool | None = None, with_margin: bool = False
    ) -> int:
        """Subscribe to open positions; with_margin cannot be combined with snapshot."""
        return int(await self._native_client.subscribe_positions(snapshot, with_margin))

    async def unsubscribe_positions(self) -> int:
        """Unsubscribe from positions."""
        return int(await self._native_client.unsubscribe_positions())

    async def subscribe_preferences(self) -> int:
        """Subscribe to account preferences; retry later if they are not available yet."""
        return int(await self._native_client.subscribe_preferences())

    async def unsubscribe_preferences(self) -> int:
        """Unsubscribe from preferences."""
        return int(await self._native_client.unsubscribe_preferences())

    async def subscribe_quotes(self, snapshot: bool = True) -> int:
        """Subscribe to your options RFQs with their best quotes, and your offers."""
        return int(await self._native_client.subscribe_quotes(snapshot))

    async def unsubscribe_quotes(self) -> int:
        """Unsubscribe from quotes."""
        return int(await self._native_client.unsubscribe_quotes())

    async def trade_request(self, method: str, params: dict[str, Any]) -> int:
        """
        Send an order-entry request by wire method; correlate recv() by req_id.

        Methods: add_order, amend_order, cancel_order, cancel_all, cancel_all_orders_after,
        batch_add, batch_cancel and set_preference. Fields Kraken marks unavailable for
        derivatives are rejected before sending; asset_class and token are added.
        """
        return int(await self._native_client.trade_request(method, json.dumps(params)))

    async def add_order(self, params: dict[str, Any]) -> int:
        """Send add_order; numbers must be JSON numbers and cl_ord_id a dashed UUID."""
        return await self.trade_request("add_order", params)

    async def amend_order(self, params: dict[str, Any]) -> int:
        """Send amend_order for one order_id or cl_ord_id."""
        return await self.trade_request("amend_order", params)

    async def cancel_order(self, params: dict[str, Any]) -> int:
        """Send cancel_order with order_id (UUIDs) or cl_ord_id lists."""
        return await self.trade_request("cancel_order", params)

    async def batch_add(self, params: dict[str, Any]) -> int:
        """Send 2 to 15 orders for one symbol; conditional close orders are not allowed."""
        return await self.trade_request("batch_add", params)

    async def batch_cancel(self, params: dict[str, Any]) -> int:
        """Cancel 2 to 50 orders by orders (UUIDs) and cl_ord_id together."""
        return await self.trade_request("batch_cancel", params)

    async def cancel_all(self) -> int:
        """Cancel every open derivatives order."""
        return int(await self._native_client.cancel_all())

    async def cancel_after(self, timeout: int) -> int:  # noqa: ASYNC109 - exchange cancel timer
        """Set the dead man's switch (cancel_all_orders_after) to 0..86400 seconds; 0 disables."""
        return int(await self._native_client.cancel_after(timeout))

    async def set_leverage_preference(self, product_symbol: str, max_leverage: float | None) -> int:
        """Fix one market's leverage, or restore cross margin with None (set_preference)."""
        return int(await self._native_client.set_leverage_preference(product_symbol, max_leverage))

    async def recv(self) -> dict[str, Any]:
        """Receive one response or channel event unchanged."""
        event = json.loads(bytes(await self._native_client.recv()))
        if not isinstance(event, dict):
            raise TypeError("Unexpected Kraken Unified WebSocket event")
        return event


class UnifiedLevel3Client(AsyncWebSocketMixin):
    """
    Kraken Unified WebSocket level3 (individual orders) for Derivatives.

    The channel needs a GetWebSocketsToken token, and Kraken documents it on the public
    endpoint wss://uws.kraken.com/v2/public. Kraken limits a connection to 200 symbols and
    rate-limits subscriptions by depth. Maintain book state and verify checksums yourself.
    """

    def __init__(
        self,
        api_key: str,
        api_secret: str,
        timeout: float = 10.0,
        spot_http_base_url: str | None = None,
        ws_base_url: str | None = None,
    ) -> None:
        """Create a level3 connection using a REST WebSocket token."""
        self._native_client = _native.KrakenUnifiedPrivateWebSocketClient(
            api_key=api_key,
            api_secret=api_secret,
            timeout=timeout,
            spot_http_base_url=spot_http_base_url,
            ws_base_url=ws_base_url or UNIFIED_PUBLIC_URL,
        )

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Use exact canonical/native symbols from a native ProductTable."""
        self._native_client.set_product_table(table)

    async def connect(self) -> str:
        """Fetch a token and connect; returns the token."""
        return str(await self._native_client.connect())

    async def close(self) -> None:
        """Close the connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application ping."""
        return int(await self._native_client.ping())

    async def subscribe_level3(
        self, product_symbols: list[str], depth: int = 10, snapshot: bool = True
    ) -> int:
        """Subscribe at depth 10, 100 or 1000; read the acknowledgements with recv."""
        return int(await self._native_client.subscribe_level3(product_symbols, depth, snapshot))

    async def unsubscribe_level3(self, product_symbols: list[str], depth: int = 10) -> int:
        """Unsubscribe at the depth used to subscribe."""
        return int(await self._native_client.unsubscribe_level3(product_symbols, depth))

    async def recv(self) -> dict[str, Any]:
        """Return one complete event, keeping order ids and checksums."""
        event = json.loads(bytes(await self._native_client.recv()))
        if not isinstance(event, dict):
            raise TypeError("Unexpected Kraken Unified WebSocket event")
        return event


class Level3Client(AsyncWebSocketMixin):
    """
    Kraken authenticated L3 feed at ws-l3.kraken.com/v2.

    Returns raw snapshots, updates, checksums and per-symbol acknowledgements.
    Maintain book state and verify checksums in the consuming trading system.
    Subscription rate and the 200-symbol connection limit are enforced by Kraken.
    """

    def __init__(
        self,
        api_key: str,
        api_secret: str,
        timeout: float = 10.0,
        spot_http_base_url: str | None = None,
        ws_base_url: str | None = None,
    ) -> None:
        """Create a dedicated L3 connection using a REST WebSocket token."""
        self._native_client = _native.KrakenPrivateWebSocketClient(
            api_key=api_key,
            api_secret=api_secret,
            timeout=timeout,
            spot_http_base_url=spot_http_base_url,
            ws_base_url=ws_base_url or "wss://ws-l3.kraken.com/v2",
        )

    async def connect(self) -> str:
        """Fetch a token and connect to the L3 service."""
        return str(await self._native_client.connect())

    async def close(self) -> None:
        """Close the connection."""
        await self._native_client.close()

    async def ping(self) -> int:
        """Send an application ping."""
        return int(await self._native_client.ping())

    async def subscribe_level3(
        self, product_symbols: list[str], depth: int = 10, snapshot: bool = True
    ) -> int:
        """Subscribe to depth 10, 100 or 1000; read acknowledgements with recv."""
        return int(await self._native_client.subscribe_level3(product_symbols, depth, snapshot))

    async def unsubscribe_level3(self, product_symbols: list[str], depth: int = 10) -> int:
        """Cancel subscriptions at their original depth."""
        return int(await self._native_client.unsubscribe_level3(product_symbols, depth))

    async def recv(self) -> dict[str, Any]:
        """Return one complete event, retaining order IDs and checksum."""
        event = json.loads(bytes(await self._native_client.recv()))
        if not isinstance(event, dict):
            raise TypeError("Unexpected Kraken L3 event")
        return event


class V1Client(AsyncWebSocketMixin):
    """
    Kraken Spot V1 event/subscription protocol, including array event payloads.

    Use a REST GetWebSocketsToken token for private channels and trading.
    Check acknowledgement status events received with `recv` after sending.
    """

    def __init__(
        self, token: str | None = None, *, timeout: float = 10.0, base_url: str | None = None
    ) -> None:
        """Select the V1 public endpoint or the private endpoint when token is set."""
        self._native_client = _native.KrakenV1WebSocketClient(token, timeout, base_url)

    async def connect(self) -> None:
        """Open V1; the initial systemStatus event remains available via recv."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close this connection."""
        await self._native_client.close()

    async def send_message(self, message: dict[str, Any], *, all_symbols: bool = False) -> None:
        """Send a documented V1 event; cancelAll/countdown require all_symbols=True."""
        message = normalize_endpoint(
            "kraken", str(message.get("event", "")), message, websocket=True
        )
        await self._native_client.send_message(encode_json(message), all_symbols)

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive a raw V1 status or market/account event."""
        return json.loads(bytes(await self._native_client.recv()))
