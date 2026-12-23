# ruff: noqa: ANN401
"""Arcus HTTP implementation mixins."""

import json
from collections.abc import Mapping
from typing import Any

from ...arcus._request_params import _params
from ._http_manager import HTTPManager, SpotHTTPManager


class TradeHTTP(HTTPManager):
    """Arcus perpetual trade methods."""

    async def sign_websocket_request(
        self,
        request_id: int,
        method_name: str,
        *,
        session_id: str | None = None,
        **params: object,
    ) -> dict[str, Any]:
        """
        Build a signed WS frame using the named REST method and its parameters.

        Does not submit an order. May fetch public market metadata for tick/step
        conversion. Batch fields (orders, cancels, modifies) accept lists.

        For a WebSocket opened with session=True, pass the session_id of that connection's
        `connected` greeting: the signature binds it, and it changes on every reconnect.
        """
        if self._native_client is None:
            await self.async_init()
        encoded = {
            k: json.dumps(v, allow_nan=False) if isinstance(v, (list, dict)) else v
            for k, v in params.items()
        }
        result = json.loads(
            await self._native_client.sign_websocket_request_async(
                request_id, method_name, _params(**encoded), session_id
            )
        )
        if not isinstance(result, dict):
            raise TypeError("Unexpected Arcus signed WebSocket frame")
        return result

    async def cancel_all_orders(
        self, product_symbol: str | None = None, valid_until: int | None = None
    ) -> Any:  # noqa: ANN401
        """Request cancel-all for this account, optionally limited to a market."""
        return await self.private_request(
            "cancel_all_orders", product_symbol=product_symbol, valid_until=valid_until
        )

    async def schedule_cancel(self, time: int, product_symbol: str | None = None) -> Any:  # noqa: ANN401
        """Arm or refresh a cancel-all deadline (absolute epoch microseconds)."""
        return await self.private_request(
            "schedule_cancel", time=time, product_symbol=product_symbol
        )

    async def disarm_scheduled_cancel(self, product_symbol: str | None = None) -> Any:  # noqa: ANN401
        """Disarm the account-wide or market-scoped cancel-all deadline."""
        return await self.private_request("disarm_scheduled_cancel", product_symbol=product_symbol)

    async def place_order(
        self,
        product_symbol: str,
        side: str,
        price: str,
        quantity: str,
        *,
        order_type: str = "LIMIT",
        time_in_force: str = "GTT",
        good_til_time: int | None = None,
        reduce_only: bool = False,
        client_order_id: str | None = None,
        tpsl_type: str | None = None,
        stop_price: str | None = None,
        min_size: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit an order; REST 200/202 is acknowledgement, not a confirmed fill.

        min_size is the minimum fill size in base-asset units.

        tpsl_type (STOP_LOSS or TAKE_PROFIT) with stop_price places one standalone trigger
        order; a LIMIT trigger must be GTT. TAKE_PROFIT needs reduce_only=True; a STOP_LOSS
        with reduce_only=False opens a position when it fires.
        """
        return await self.private_request(
            "place_order",
            product_symbol=product_symbol,
            side=side,
            price=price,
            quantity=quantity,
            order_type=order_type,
            time_in_force=time_in_force,
            good_til_time=good_til_time,
            reduce_only=reduce_only,
            client_order_id=client_order_id,
            tpsl_type=tpsl_type,
            stop_price=stop_price,
            min_size=min_size,
        )

    async def modify_order(
        self,
        product_symbol: str,
        side: str,
        price: str,
        quantity: str,
        good_til_time: int,
        time_in_force: str,
        reduce_only: bool,
        *,
        order_id: str | None = None,
        client_order_id: str | None = None,
    ) -> Any:  # noqa: ANN401
        """Modify one Perps order by server or client ID; acknowledgement is not a fill."""
        return await self.private_request(
            "modify_order",
            product_symbol=product_symbol,
            side=side,
            price=price,
            quantity=quantity,
            good_til_time=good_til_time,
            time_in_force=time_in_force,
            reduce_only=reduce_only,
            order_id=order_id,
            client_order_id=client_order_id,
        )

    async def cancel_order(
        self,
        product_symbol: str,
        order_id: str | None = None,
        client_order_id: str | None = None,
        valid_until: int | None = None,
    ) -> Any:  # noqa: ANN401
        """Cancel by server ``order_id`` or by ``client_order_id``; give exactly one."""
        return await self.private_request(
            "cancel_order",
            product_symbol=product_symbol,
            order_id=order_id,
            client_order_id=client_order_id,
            valid_until=valid_until,
        )


class SpotTradeHTTP(SpotHTTPManager):
    """Arcus spot trade methods."""

    async def build_signed_quote(
        self,
        quote: Mapping[str, Any],
        taker: str,
        signature: str,
        *,
        permits: list[Mapping[str, Any]] | None = None,
        route_tag: str | None = None,
        builder_fee_bps: int | None = None,
    ) -> dict[str, Any]:
        """Build a validated submit body from an externally signed firm quote."""
        if self._native_client is None:
            await self.async_init()
        return self._native_client.build_signed_quote_json(
            json.dumps(dict(quote), separators=(",", ":")),
            taker,
            signature,
            None if permits is None else json.dumps(permits, separators=(",", ":")),
            route_tag,
            builder_fee_bps,
        )

    async def submit_signed_quote(self, signed_quote: Mapping[str, Any]) -> Any:  # noqa: ANN401
        """Submit a wallet-signed Arcus quote; this can execute a real spot trade."""
        return await self._call(
            "private_request",
            "submit_signed_quote",
            [("signed_quote_json", json.dumps(dict(signed_quote), separators=(",", ":")))],
        )

    async def submit_signed_option_quote(
        self,
        signed_quote: Mapping[str, Any],
        *,
        instrument: Mapping[str, Any] | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit a wallet-signed option quote (mainnet only); this can execute a real trade.

        Build signed_quote with build_signed_quote. instrument is the book entry's series
        terms, required to buy a series that has not been created on-chain yet.
        Source: https://docs.arcus.xyz/api-reference/options/introduction
        """
        body = dict(signed_quote)
        if instrument is not None:
            body["instrument"] = dict(instrument)
        return await self._call(
            "private_request",
            "submit_signed_option_quote",
            [("signed_quote_json", json.dumps(body, separators=(",", ":")))],
        )

    async def submit_signed_deposit(self, signed_deposit: Mapping[str, Any]) -> Any:  # noqa: ANN401
        """
        POST /v1/deposit: relay a wallet-signed gasless deposit to a perpetual account.

        Moves real funds on submit. The body holds owner, accountIndex, token, amount,
        destination (bridgeVault or paxosDepositProxy), anyoneCanExecuteCancel, permitNonce,
        deadline, signature and an optional ERC-2612 permit.
        Source: https://docs.arcus.xyz/api-reference/spot/introduction
        """
        return await self._call(
            "private_request",
            "submit_signed_deposit",
            [("signed_deposit_json", json.dumps(dict(signed_deposit), separators=(",", ":")))],
        )
