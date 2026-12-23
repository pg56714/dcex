"""Asynchronous authenticated Ondo order methods."""

# ruff: noqa: ANN401

from typing import Any

from ._batch_http import TradeHTTPBatchHTTP
from ._http_manager import HTTPManager


class TradeHTTP(TradeHTTPBatchHTTP, HTTPManager):
    async def get_orders(
        self,
        market: str | None = None,
        status: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
    ) -> Any:
        return await self._native_private(
            "get_orders",
            market=market,
            status=status,
            limit=limit,
            cursor=cursor,
            startTime=startTime,
            endTime=endTime,
        )

    async def get_fills_by_order(self, orderID: str) -> Any:
        return await self._native_private("get_fills_by_order", orderID=orderID)

    async def place_twap_order(
        self,
        market: str,
        side: str,
        size: str,
        runningTime: int,
        frequency: int,
        reduceOnly: bool | None = None,
        maxPrice: str | None = None,
        minPrice: str | None = None,
    ) -> Any:
        return await self._native_private(
            "place_twap_order",
            market=market,
            side=side,
            size=size,
            runningTime=runningTime,
            frequency=frequency,
            reduceOnly=reduceOnly,
            maxPrice=maxPrice,
            minPrice=minPrice,
        )

    async def get_twap_order(self, orderID: str) -> Any:
        return await self._native_private("get_twap_order", orderID=orderID)

    async def cancel_twap_order(self, orderID: str) -> Any:
        return await self._native_private("cancel_twap_order", orderID=orderID)

    async def get_twap_order_fills(self, orderID: str) -> Any:
        return await self._native_private("get_twap_order_fills", orderID=orderID)

    async def get_running_twap_orders(self, market: str | None = None) -> Any:
        return await self._native_private("get_running_twap_orders", market=market)

    async def get_twap_order_history(
        self,
        market: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
    ) -> Any:
        return await self._native_private(
            "get_twap_order_history",
            market=market,
            limit=limit,
            cursor=cursor,
            startTime=startTime,
            endTime=endTime,
        )

    async def export_orders_csv(
        self,
        market: str | None = None,
        status: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
    ) -> Any:
        return await self._native_private(
            "export_orders_csv",
            market=market,
            status=status,
            startTime=startTime,
            endTime=endTime,
        )

    async def export_fills_csv(
        self,
        market: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
    ) -> Any:
        return await self._native_private(
            "export_fills_csv",
            market=market,
            startTime=startTime,
            endTime=endTime,
        )

    async def get_stop_orders(self) -> Any:
        return await self._native_private("get_stop_orders")

    async def set_stop_order(
        self,
        market: str,
        positionDirection: str,
        type: str,
        triggerPrice: str,
        quantity: str | None = None,
        builderCode: dict[str, object] | None = None,
        clientOrderId: str | None = None,
    ) -> Any:
        return await self._native_private(
            "set_stop_order",
            market=market,
            positionDirection=positionDirection,
            type=type,
            triggerPrice=triggerPrice,
            quantity=quantity,
            builderCode=builderCode,
            clientOrderId=clientOrderId,
        )

    async def remove_stop_order(self, market: str, type: str | None = None) -> Any:
        return await self._native_private("remove_stop_order", market=market, type=type)

    async def amend_order(
        self,
        orderID: str,
        version: int,
        size: str | None = None,
        price: str | None = None,
        postOnly: bool | None = None,
    ) -> Any:
        """
        PATCH /v1/perps/orders/{orderID}: change an open limit order's size, price or both.

        orderID is the order ID or client:{clientOrderId}; version is the order's amend count
        from your latest view of it (0 if never amended), and a stale one returns 409
        amend_version_mismatch with nothing changed. size is the new total size including any
        filled quantity; an omitted field keeps its value. postOnly=True rejects an amend whose
        new price would trade instead of filling it.
        """
        return await self._native_private(
            "amend_order",
            orderID=orderID,
            version=version,
            size=size,
            price=price,
            postOnly=postOnly,
        )

    async def amend_stop_order(
        self,
        orderID: str,
        version: int,
        triggerPrice: str | None = None,
        quantity: str | None = None,
    ) -> Any:
        """
        PATCH /v1/perps/stop_order/{orderID}: change an untriggered take profit or stop loss.

        orderID is the stop order's ID and version its amend count (0 if never amended); a
        stale version returns 409 amend_version_mismatch. quantity applies only to a stop
        order that closes part of the position.
        """
        return await self._native_private(
            "amend_stop_order",
            orderID=orderID,
            version=version,
            triggerPrice=triggerPrice,
            quantity=quantity,
        )

    async def get_order(self, orderID: str) -> Any:
        return await self._native_private("get_order", orderID=orderID)

    async def place_order(self, **order: object) -> Any:
        return await self._native_private("place_order", **order)

    async def cancel_order(self, orderID: str) -> Any:
        return await self._native_private("cancel_order", orderID=orderID)

    async def cancel_all_orders(self, market: str | None = None) -> Any:
        return await self._native_private("cancel_all_orders", market=market)

    async def get_fills(
        self,
        market: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
    ) -> Any:
        return await self._native_private(
            "get_fills",
            market=market,
            limit=limit,
            cursor=cursor,
            startTime=startTime,
            endTime=endTime,
        )
