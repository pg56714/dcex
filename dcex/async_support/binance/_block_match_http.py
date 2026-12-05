"""Binance Spot Block Matching methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class BlockMatchHTTP(AccountHTTP, MarketHTTP):
    """Spot Block Matching; placing, taking, extending and cancelling change account state."""

    async def cancel_block_match_order(
        self,
        *,
        order_id: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Cancel (TRADE).

        POST /sapi/v1/block-match/order/cancel.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#order-cancel
        """
        return await self._native_private(
            "cancel_block_match_order", self._params(orderId=order_id, recvWindow=recv_window)
        )

    async def extend_block_match_order(
        self,
        *,
        order_id: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Extend (TRADE).

        POST /sapi/v1/block-match/order/extend. Each call moves the order's expiry to 30 minutes
        from now.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#order-extend
        """
        return await self._native_private(
            "extend_block_match_order", self._params(orderId=order_id, recvWindow=recv_window)
        )

    async def place_block_match_order(
        self,
        *,
        symbol: str,
        side: str,
        price: str,
        amount: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Place (TRADE).

        POST /sapi/v1/block-match/order/place. symbol is the BASE/QUOTE pair, for example BTC/USDT,
        sent as written. The order expires after 30 minutes unless it is taken.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#order-place
        """
        return await self._native_private(
            "place_block_match_order",
            self._params(
                symbol=symbol, side=side, price=price, amount=amount, recvWindow=recv_window
            ),
        )

    async def take_block_match_order(
        self,
        *,
        settlement_key: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Take (TRADE).

        POST /sapi/v1/block-match/order/take.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#order-take
        """
        return await self._native_private(
            "take_block_match_order",
            self._params(settlementKey=settlement_key, recvWindow=recv_window),
        )

    async def get_open_block_match_orders(
        self,
        *,
        page: int,
        rows: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query open order (USER_DATA).

        GET /sapi/v1/block-match/order/query-open-order.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#query-open-order
        """
        return await self._native_private(
            "get_open_block_match_orders",
            self._params(page=page, rows=rows, recvWindow=recv_window),
        )

    async def get_block_match_order_history(
        self,
        *,
        start_time: int,
        end_time: int,
        page: int,
        rows: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Order History (USER_DATA).

        GET /sapi/v1/block-match/order/query-order-history.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#query-order-history
        """
        return await self._native_private(
            "get_block_match_order_history",
            self._params(
                startTime=start_time, endTime=end_time, page=page, rows=rows, recvWindow=recv_window
            ),
        )

    async def get_block_match_symbols(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Symbols (USER_DATA).

        POST /sapi/v1/block-match/symbols. Binance documents this read as a POST.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-spot-block-matching/api/rest-api/~#symbols
        """
        return await self._native_private(
            "get_block_match_symbols", self._params(recvWindow=recv_window)
        )
