"""Fund movement and batch endpoint mixins."""

from json import dumps
from typing import Any

from ._http_manager import HTTPManager


class TradeHTTPBatchHTTP(HTTPManager):
    """Batch methods moved from TradeHTTP."""

    async def place_spot_batch_orders(
        self,
        product_symbol: str,
        orders: list[dict[str, Any]],
        *,
        validate: bool | None = None,
        deadline: str | None = None,
        asset_class: str | None = None,
        broker: str | None = None,
    ) -> dict[str, Any]:
        """
        Submit 2..15 orders for one pair as a signed JSON batch.

        ``broker`` is the API Partner Program's IIBAN, sent once for the whole batch.
        """
        return await self._native_private(
            "place_spot_batch_orders",
            self._native_params(
                product_symbol=product_symbol,
                orders=dumps(orders),
                validate=validate,
                deadline=deadline,
                asset_class=asset_class,
                broker=broker,
            ),
        )

    async def cancel_spot_batch_orders(
        self, *, orders: list[str | int] | None = None, cl_ord_ids: list[str] | None = None
    ) -> dict[str, Any]:
        """Cancel up to 50 txids/userrefs or client order identifiers."""
        return await self._native_private(
            "cancel_spot_batch_orders",
            self._native_params(
                orders=dumps(orders) if orders is not None else None,
                cl_ord_ids=dumps(cl_ord_ids) if cl_ord_ids is not None else None,
            ),
        )

    async def place_spot_group_order(
        self,
        product_symbol: str,
        group_type: str,
        orders: list[dict[str, Any]],
        *,
        primary_order: dict[str, Any] | None = None,
        deadline: str | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/AddGroup: place an ``oco``, ``oto`` or ``bracket`` order group.

        Orders use AddOrder field names with string prices and volumes; the pair comes from
        ``product_symbol``. ``oco`` takes two orders on one side. ``oto`` takes a
        ``primary_order`` and one opposite order, ``bracket`` a ``primary_order`` with one
        profit-taking and one loss-limiting order. All orders share one volume.

        Source: https://docs.kraken.com/api-reference/trading/add-group
        """
        return await self._native_private(
            "place_spot_group_order",
            self._native_params(
                product_symbol=product_symbol,
                group_type=group_type,
                orders=dumps(orders),
                primary_order=dumps(primary_order) if primary_order is not None else None,
                deadline=deadline,
                asset_class=asset_class,
            ),
        )

    async def cancel_spot_group_order(self, group_id: str) -> dict[str, Any]:
        """
        POST /0/private/CancelGroup: cancel every order of a group and close it.

        Source: https://docs.kraken.com/api-reference/trading/cancel-group
        """
        return await self._native_private(
            "cancel_spot_group_order", self._native_params(group_id=group_id)
        )

    async def manage_futures_batch_orders(
        self,
        orders: list[dict[str, Any]],
        *,
        process_before: str | None = None,
        broker: str | None = None,
    ) -> dict[str, Any]:
        """
        Send, edit or cancel 1 to 500 instructions; price and size fields are JSON numbers.

        ``broker`` is the API Partner Program's IIBAN, sent once for the whole batch.
        """
        return await self._native_private(
            "manage_futures_batch_orders",
            self._native_params(orders=dumps(orders), processBefore=process_before, broker=broker),
        )
