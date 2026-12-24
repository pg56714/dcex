"""Arcus market/account streams and signed trading RPC."""

import json
import os
from typing import Any

from .._native_http import load_native
from ._base import AsyncWebSocketMixin


class PublicClient(AsyncWebSocketMixin):
    """Read-only Arcus WebSocket channels on one multiplexed connection."""

    def set_product_table(self, table: Any) -> None:  # noqa: ANN401
        """Resolve symbols with a ProductTableManager, refreshes included, or a ProductTable."""
        self._native_client.set_product_table(getattr(table, "_native_table", table))

    def __init__(
        self,
        *,
        testnet: bool = False,
        timeout: float = 10.0,
        base_url: str | None = None,
        session: bool = False,
    ) -> None:
        """
        Set up the connection; session=True opens it in session mode.

        Arcus recommends session mode for trading. Its `connected` greeting carries a
        session_id to pass to the REST client's sign_websocket_request.
        """
        kwargs: dict[str, Any] = {"testnet": testnet, "timeout": timeout}
        if base_url is not None:
            kwargs["base_url"] = base_url
        if session:
            kwargs["session"] = True
        self._native_client = load_native().ArcusWebSocketClient(**kwargs)

    def is_connected(self) -> bool:
        """Return whether the socket is connected."""
        return bool(self._native_client.is_connected())

    async def connect(self) -> None:
        """Open the socket."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the socket."""
        await self._native_client.close()

    async def ping(self) -> None:
        """Send a WebSocket ping."""
        await self._native_client.ping()

    async def get_request(self, request_id: int, method: str, payload: dict[str, Any]) -> None:
        """Send read-only RPC; match the numeric response id returned by recv."""
        await self._native_client.get_request(
            request_id, method, json.dumps(payload, allow_nan=False)
        )

    async def subscribe(
        self,
        channel: str,
        id: str | None = None,
        *,
        account_index: int | None = None,
        market: str | None = None,
        snapshot: bool | None = None,
        n_recent_closed: int | None = None,
        n_fills: int | None = None,
        n_levels: int | None = None,
        sig_figs: int | None = None,
        round_step: int | None = None,
        throttle_ms: int | None = None,
    ) -> None:
        """
        Subscribe to a market/global or address-scoped channel.

        Address-scoped channels take account_index (subaccount 0-9, default 0); positions,
        orders and userFills take a market filter (ticker or numeric market ID); orders takes
        n_recent_closed and userFills n_fills (1-500). snapshot=False skips the initial
        snapshot. l2Orderbook and l2OrderbookUpdates take n_levels (1-100); l2Orderbook
        takes sig_figs (2-5) and, with sig_figs=5, round_step (1, 2 or 5); bbo and
        oraclePrices take throttle_ms (100, 250, 500, 1000 or 2000). Unsubscribe with the
        same account_index, market, sig_figs and round_step.
        """
        await self._native_client.subscribe(
            channel,
            id,
            account_index,
            market,
            snapshot,
            n_recent_closed,
            n_fills,
            n_levels,
            sig_figs,
            round_step,
            throttle_ms,
        )

    async def unsubscribe(
        self,
        channel: str,
        id: str | None = None,
        *,
        account_index: int | None = None,
        market: str | None = None,
        sig_figs: int | None = None,
        round_step: int | None = None,
    ) -> None:
        """Remove a subscription; repeat its account_index, market, sig_figs and round_step."""
        await self._native_client.unsubscribe(
            channel, id, account_index, market, sig_figs, round_step
        )

    async def subscribe_bbo(self, market: str) -> None:
        """Subscribe to best-bid/offer updates for a display-name market."""
        await self.subscribe("bbo", market)

    async def subscribe_orderbook(self, market: str) -> None:
        """Subscribe to L2 order-book snapshots."""
        await self.subscribe("l2Orderbook", market)

    async def subscribe_trades(self, market: str) -> None:
        """Subscribe to public market trades."""
        await self.subscribe("trades", market)

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode a WebSocket event."""
        event = json.loads(await self._native_client.recv())
        if isinstance(event, dict | list):
            return event
        raise RuntimeError("Unexpected Arcus WebSocket event payload.")


class PrivateClient(PublicClient):
    """
    Address-scoped order/account streams; Arcus makes these publicly readable.

    account_index selects the subaccount (0-9) the subscribe_* helpers stream; None keeps
    Arcus's default, subaccount 0.
    """

    def __init__(
        self,
        address: str | None = None,
        *,
        testnet: bool = False,
        timeout: float = 10.0,
        base_url: str | None = None,
        account_index: int | None = None,
        session: bool = False,
    ) -> None:
        super().__init__(testnet=testnet, timeout=timeout, base_url=base_url, session=session)
        self.address = address or os.getenv("ARCUS_ADDRESS")
        if not self.address:
            raise ValueError("Arcus account WebSocket requires a wallet address.")
        self.account_index = account_index

    async def post_request(self, signed_frame: dict[str, Any]) -> None:
        """
        Send a REST client's sign_websocket_request result unchanged.

        Read the 202 acknowledgement with recv, then follow orders/userFills for
        terminal status. Query status before retrying after a timeout.
        """
        address = signed_frame.get("request", {}).get("payload", {}).get("address")
        if (
            not isinstance(address, str)
            or self.address is None
            or address.lower() != self.address.lower()
        ):
            raise ValueError("Signed frame address differs from WebSocket account")
        await self._native_client.post_request(json.dumps(signed_frame, allow_nan=False))

    async def subscribe_settle_loan_results(self) -> None:
        """Subscribe to applied and rejected loan-settlement results."""
        await self.subscribe("settleLoanResults", self.address, account_index=self.account_index)

    async def subscribe_account(self) -> None:
        """Subscribe to account snapshots and state updates."""
        await self.subscribe("account", self.address, account_index=self.account_index)

    async def subscribe_orders(self) -> None:
        """Subscribe to order acknowledgements and terminal state."""
        await self.subscribe("orders", self.address, account_index=self.account_index)

    async def subscribe_fills(self) -> None:
        """Subscribe to account fills."""
        await self.subscribe("userFills", self.address, account_index=self.account_index)

    async def subscribe_positions(self) -> None:
        """Subscribe to open position updates."""
        await self.subscribe("positions", self.address, account_index=self.account_index)


class OptionsClient(AsyncWebSocketMixin):
    """
    Indicative Arcus options book, one underlying and expiry per subscription (mainnet only).

    Call ping about every 30 seconds; Arcus closes a connection that sends nothing for 60.
    """

    def __init__(self, *, timeout: float = 10.0, base_url: str | None = None) -> None:
        kwargs: dict[str, Any] = {"timeout": timeout}
        if base_url is not None:
            kwargs["base_url"] = base_url
        self._native_client = load_native().ArcusOptionsWebSocketClient(**kwargs)

    def is_connected(self) -> bool:
        """Return whether the socket is connected."""
        return bool(self._native_client.is_connected())

    async def connect(self) -> None:
        """Open the socket."""
        await self._native_client.connect()

    async def close(self) -> None:
        """Close the socket."""
        await self._native_client.close()

    async def ping(self) -> None:
        """Send the keep-alive message; Arcus answers with a `pong` event."""
        await self._native_client.ping()

    async def subscribe_book(self, underlying: str, expiry: int) -> None:
        """
        Subscribe to an underlying such as NVDA and an expiry in Unix seconds.

        A `snapshot` comes first, then `update` events whose `seq` rises by one; on a gap,
        unsubscribe and subscribe again. One connection holds at most 8 subscriptions.
        """
        await self._native_client.subscribe_book(underlying, expiry)

    async def unsubscribe_book(self, underlying: str, expiry: int) -> None:
        """Stop one underlying and expiry."""
        await self._native_client.unsubscribe_book(underlying, expiry)

    async def recv(self) -> dict[str, Any] | list[Any]:
        """Receive and decode a WebSocket event."""
        event = json.loads(await self._native_client.recv())
        if isinstance(event, dict | list):
            return event
        raise RuntimeError("Unexpected Arcus options WebSocket event payload.")


def public(
    *,
    testnet: bool = False,
    timeout: float = 10.0,
    base_url: str | None = None,
    session: bool = False,
) -> PublicClient:
    """Create an Arcus market WebSocket client."""
    return PublicClient(testnet=testnet, timeout=timeout, base_url=base_url, session=session)


def private(
    address: str | None = None,
    *,
    testnet: bool = False,
    timeout: float = 10.0,
    base_url: str | None = None,
    account_index: int | None = None,
    session: bool = False,
) -> PrivateClient:
    """Create an Arcus address-scoped WebSocket client."""
    return PrivateClient(
        address=address,
        testnet=testnet,
        timeout=timeout,
        base_url=base_url,
        account_index=account_index,
        session=session,
    )


def options(*, timeout: float = 10.0, base_url: str | None = None) -> OptionsClient:
    """Create an Arcus options-book WebSocket client."""
    return OptionsClient(timeout=timeout, base_url=base_url)


__all__ = ["OptionsClient", "PrivateClient", "PublicClient", "options", "private", "public"]
