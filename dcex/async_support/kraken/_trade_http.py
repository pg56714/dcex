"""Kraken private trade async HTTP client."""
# ruff: noqa: ASYNC109

from json import dumps
from typing import Any

from dcex._input_codec import encode_json

from ._batch_http import TradeHTTPBatchHTTP
from ._custody_http import TradeHTTPCustodyHTTP
from ._http_manager import HTTPManager
from ._institutional_http import TradeHTTPInstitutionalHTTP
from ._pay_http import TradeHTTPPayHTTP
from ._transfers_http import TradeHTTPTransfersHTTP
from ._withdrawals_http import TradeHTTPWithdrawalsHTTP


class TradeHTTP(
    TradeHTTPBatchHTTP,
    TradeHTTPTransfersHTTP,
    TradeHTTPWithdrawalsHTTP,
    TradeHTTPInstitutionalHTTP,
    TradeHTTPPayHTTP,
    TradeHTTPCustodyHTTP,
    HTTPManager,
):
    """Async HTTP client for Kraken private trading operations."""

    async def place_spot_order(
        self,
        product_symbol: str,
        side: str,
        ordertype: str,
        volume: str,
        price: str | None = None,
        price2: str | None = None,
        displayvol: str | None = None,
        leverage: str | None = None,
        oflags: str | None = None,
        timeinforce: str | None = None,
        expiretm: str | None = None,
        starttm: str | None = None,
        asset_class: str | None = None,
        trigger: str | None = None,
        stptype: str | None = None,
        reduce_only: bool | None = None,
        userref: int | None = None,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
        deadline: str | None = None,
        broker: str | None = None,
        close_ordertype: str | None = None,
        close_price: str | None = None,
        close_price2: str | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot order."""
        if userref is not None and cl_ord_id is not None:
            raise ValueError("userref and cl_ord_id are mutually exclusive.")
        return await self._native_private(
            "place_spot_order",
            self._native_params(
                product_symbol=product_symbol,
                type=side,
                ordertype=ordertype,
                volume=volume,
                price=price,
                price2=price2,
                displayvol=displayvol,
                leverage=leverage,
                oflags=oflags,
                timeinforce=timeinforce,
                expiretm=expiretm,
                starttm=starttm,
                asset_class=asset_class,
                trigger=trigger,
                stptype=stptype,
                reduce_only=reduce_only,
                userref=userref,
                cl_ord_id=cl_ord_id,
                validate=validate,
                deadline=deadline,
                broker=broker,
                **{
                    "close[ordertype]": close_ordertype,
                    "close[price]": close_price,
                    "close[price2]": close_price2,
                },
            ),
        )

    async def place_spot_market_order(
        self,
        product_symbol: str,
        side: str,
        volume: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot market order."""
        return await self._native_private(
            "place_spot_market_order",
            self._native_params(
                product_symbol=product_symbol,
                type=side,
                volume=volume,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_market_buy_order(
        self,
        product_symbol: str,
        volume: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot market buy order."""
        return await self._native_private(
            "place_spot_market_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_market_sell_order(
        self,
        product_symbol: str,
        volume: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot market sell order."""
        return await self._native_private(
            "place_spot_market_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_limit_order(
        self,
        product_symbol: str,
        side: str,
        volume: str,
        price: str,
        timeinforce: str | None = None,
        oflags: str | None = None,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot limit order."""
        return await self._native_private(
            "place_spot_limit_order",
            self._native_params(
                product_symbol=product_symbol,
                type=side,
                volume=volume,
                price=price,
                timeinforce=timeinforce,
                oflags=oflags,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_limit_buy_order(
        self,
        product_symbol: str,
        volume: str,
        price: str,
        timeinforce: str | None = None,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot limit buy order."""
        return await self._native_private(
            "place_spot_limit_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                price=price,
                timeinforce=timeinforce,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_limit_sell_order(
        self,
        product_symbol: str,
        volume: str,
        price: str,
        timeinforce: str | None = None,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot limit sell order."""
        return await self._native_private(
            "place_spot_limit_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                price=price,
                timeinforce=timeinforce,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_post_only_limit_order(
        self,
        product_symbol: str,
        side: str,
        volume: str,
        price: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot post-only limit order."""
        return await self._native_private(
            "place_spot_post_only_limit_order",
            self._native_params(
                product_symbol=product_symbol,
                type=side,
                volume=volume,
                price=price,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_post_only_limit_buy_order(
        self,
        product_symbol: str,
        volume: str,
        price: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot post-only limit buy order."""
        return await self._native_private(
            "place_spot_post_only_limit_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                price=price,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def place_spot_post_only_limit_sell_order(
        self,
        product_symbol: str,
        volume: str,
        price: str,
        cl_ord_id: str | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken spot post-only limit sell order."""
        return await self._native_private(
            "place_spot_post_only_limit_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                volume=volume,
                price=price,
                cl_ord_id=cl_ord_id,
                validate=validate,
            ),
        )

    async def get_spot_open_orders(
        self,
        trades: bool | None = None,
        userref: int | None = None,
        cl_ord_id: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        consolidate_taker: bool | None = None,
        with_cursor: bool | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        aclass: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot open orders; aclass limits them to one asset class."""
        return await self._native_private(
            "get_spot_open_orders",
            self._native_params(
                trades=trades,
                userref=userref,
                cl_ord_id=cl_ord_id,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                consolidate_taker=consolidate_taker,
                with_cursor=with_cursor,
                cursor=cursor,
                limit=limit,
                aclass=aclass,
            ),
        )

    async def get_spot_closed_orders(
        self,
        trades: bool | None = None,
        userref: int | None = None,
        cl_ord_id: str | None = None,
        start: int | str | None = None,
        end: int | str | None = None,
        ofs: int | None = None,
        closetime: str | None = None,
        consolidate_taker: bool | None = None,
        without_count: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        with_cursor: bool | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot closed orders."""
        return await self._native_private(
            "get_spot_closed_orders",
            self._native_params(
                trades=trades,
                userref=userref,
                cl_ord_id=cl_ord_id,
                start=start,
                end=end,
                ofs=ofs,
                closetime=closetime,
                consolidate_taker=consolidate_taker,
                without_count=without_count,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                with_cursor=with_cursor,
                cursor=cursor,
            ),
        )

    async def get_spot_orders(
        self,
        txid: str,
        trades: bool | None = None,
        userref: int | None = None,
        consolidate_taker: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        cl_ord_id: str | None = None,
    ) -> dict[str, Any]:
        """Query Kraken spot order info by transaction id."""
        return await self._native_private(
            "get_spot_orders",
            self._native_params(
                txid=txid,
                trades=trades,
                userref=userref,
                consolidate_taker=consolidate_taker,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                cl_ord_id=cl_ord_id,
            ),
        )

    async def get_spot_trade_history(
        self,
        type_: str | None = None,
        trades: bool | None = None,
        start: int | str | None = None,
        end: int | str | None = None,
        ofs: int | None = None,
        without_count: bool | None = None,
        consolidate_taker: bool | None = None,
        ledgers: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        with_cursor: bool | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        pair: str | None = None,
        aclass: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot trades/fills history."""
        return await self._native_private(
            "get_spot_trade_history",
            self._native_params(
                type_=type_,
                trades=trades,
                start=start,
                end=end,
                ofs=ofs,
                without_count=without_count,
                consolidate_taker=consolidate_taker,
                ledgers=ledgers,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                with_cursor=with_cursor,
                cursor=cursor,
                limit=limit,
                pair=pair,
                aclass=aclass,
            ),
        )

    async def amend_spot_order(
        self,
        *,
        txid: str | None = None,
        cl_ord_id: str | None = None,
        order_qty: str | None = None,
        display_qty: str | None = None,
        limit_price: str | None = None,
        trigger_price: str | None = None,
        pair: str | None = None,
        post_only: bool | None = None,
        deadline: str | None = None,
    ) -> dict[str, Any]:
        """Amend in place with AmendOrder; legacy edit_spot_order replaces the order ID."""
        return await self._native_private("amend_spot_order", self._native_params(**locals()))

    async def cancel_spot_order(
        self,
        txid: str | None = None,
        userref: int | None = None,
        cl_ord_id: str | None = None,
    ) -> dict[str, Any]:
        """Cancel a Kraken spot order."""
        if sum(value is not None for value in (txid, userref, cl_ord_id)) != 1:
            raise ValueError("Specify exactly one of txid, userref, or cl_ord_id.")
        return await self._native_private(
            "cancel_spot_order",
            self._native_params(txid=txid, userref=userref, cl_ord_id=cl_ord_id),
        )

    async def cancel_spot_all_orders(self) -> dict[str, Any]:
        """Cancel all Kraken spot open orders."""
        return await self._native_private("cancel_spot_all_orders", [])

    async def cancel_spot_all_orders_after(  # noqa: ASYNC109
        self, timeout: str
    ) -> dict[str, Any]:
        """Set Kraken's spot cancel-all dead-man switch timeout in seconds."""
        return await self._native_private(
            "cancel_spot_all_orders_after", self._native_params(timeout=timeout)
        )

    async def get_spot_websocket_token(self) -> dict[str, Any]:
        """Retrieve a Kraken authenticated WebSocket token."""
        return await self._native_private("get_spot_websocket_token", [])

    async def place_futures_order(
        self,
        product_symbol: str,
        side: str,
        orderType: str,
        size: int | str,
        limitPrice: str | None = None,
        stopPrice: str | None = None,
        cliOrdId: str | None = None,
        triggerSignal: str | None = None,
        reduceOnly: bool | None = None,
        processBefore: str | None = None,
        trailingStopMaxDeviation: str | None = None,
        trailingStopDeviationUnit: str | None = None,
        limitPriceOffsetValue: str | None = None,
        limitPriceOffsetUnit: str | None = None,
        broker: str | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures order."""
        return await self._native_private(
            "place_futures_order",
            self._native_params(
                product_symbol=product_symbol,
                side=side,
                orderType=orderType,
                size=size,
                limitPrice=limitPrice,
                stopPrice=stopPrice,
                cliOrdId=cliOrdId,
                triggerSignal=triggerSignal,
                reduceOnly=reduceOnly,
                processBefore=processBefore,
                trailingStopMaxDeviation=trailingStopMaxDeviation,
                trailingStopDeviationUnit=trailingStopDeviationUnit,
                limitPriceOffsetValue=limitPriceOffsetValue,
                limitPriceOffsetUnit=limitPriceOffsetUnit,
                broker=broker,
            ),
        )

    async def place_futures_market_order(
        self,
        product_symbol: str,
        side: str,
        size: int | str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures market order."""
        return await self._native_private(
            "place_futures_market_order",
            self._native_params(
                product_symbol=product_symbol,
                side=side,
                size=size,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_market_buy_order(
        self,
        product_symbol: str,
        size: int | str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures market buy order."""
        return await self._native_private(
            "place_futures_market_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_market_sell_order(
        self,
        product_symbol: str,
        size: int | str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures market sell order."""
        return await self._native_private(
            "place_futures_market_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_limit_order(
        self,
        product_symbol: str,
        side: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures limit order."""
        return await self._native_private(
            "place_futures_limit_order",
            self._native_params(
                product_symbol=product_symbol,
                side=side,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_limit_buy_order(
        self,
        product_symbol: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures limit buy order."""
        return await self._native_private(
            "place_futures_limit_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_limit_sell_order(
        self,
        product_symbol: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures limit sell order."""
        return await self._native_private(
            "place_futures_limit_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_post_only_limit_order(
        self,
        product_symbol: str,
        side: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures post-only limit order."""
        return await self._native_private(
            "place_futures_post_only_limit_order",
            self._native_params(
                product_symbol=product_symbol,
                side=side,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_post_only_limit_buy_order(
        self,
        product_symbol: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures post-only limit buy order."""
        return await self._native_private(
            "place_futures_post_only_limit_buy_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def place_futures_post_only_limit_sell_order(
        self,
        product_symbol: str,
        size: int | str,
        price: str,
        cliOrdId: str | None = None,
        reduceOnly: bool | None = None,
    ) -> dict[str, Any]:
        """Place a Kraken Futures post-only limit sell order."""
        return await self._native_private(
            "place_futures_post_only_limit_sell_order",
            self._native_params(
                product_symbol=product_symbol,
                size=size,
                price=price,
                cliOrdId=cliOrdId,
                reduceOnly=reduceOnly,
            ),
        )

    async def get_futures_open_orders(self) -> dict[str, Any]:
        """Retrieve Kraken Futures open orders."""
        return await self._native_private("get_futures_open_orders", [])

    async def get_futures_order_status(
        self,
        orderIds: list[str] | None = None,
        cliOrdIds: list[str] | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures order status for specific order IDs."""
        return await self._native_private(
            "get_futures_order_status",
            self._native_params(orderIds=orderIds, cliOrdIds=cliOrdIds),
        )

    async def edit_futures_order(
        self,
        *,
        orderId: str | None = None,  # noqa: N803
        cliOrdId: str | None = None,  # noqa: N803
        size: int | str | None = None,
        limitPrice: str | None = None,  # noqa: N803
        stopPrice: str | None = None,  # noqa: N803
        trailingStopMaxDeviation: str | None = None,  # noqa: N803
        trailingStopDeviationUnit: str | None = None,  # noqa: N803
        qtyMode: str | None = None,  # noqa: N803
        processBefore: str | None = None,  # noqa: N803
    ) -> dict[str, Any]:
        """Edit an open Kraken futures order."""
        return await self._native_private("edit_futures_order", self._native_params(**locals()))

    async def cancel_futures_order(
        self,
        order_id: str | None = None,
        cliOrdId: str | None = None,
        processBefore: str | None = None,
    ) -> dict[str, Any]:
        """Cancel a Kraken Futures order."""
        if sum(value is not None for value in (order_id, cliOrdId)) != 1:
            raise ValueError("Specify exactly one of order_id or cliOrdId.")
        return await self._native_private(
            "cancel_futures_order",
            self._native_params(
                order_id=order_id,
                cliOrdId=cliOrdId,
                processBefore=processBefore,
            ),
        )

    async def cancel_futures_all_orders(
        self,
        product_symbol: str | None = None,
    ) -> dict[str, Any]:
        """Cancel all Kraken Futures open orders, optionally filtered by product."""
        return await self._native_private(
            "cancel_futures_all_orders",
            self._native_params(product_symbol=product_symbol),
        )

    async def cancel_futures_all_orders_after(self, timeout: int | None = None) -> dict[str, Any]:
        """
        Cancel all futures orders after timeout seconds; zero disables the timer.

        The docs make timeout optional; without it no timer value is sent.
        """
        return await self._native_private(
            "cancel_futures_all_orders_after", self._native_params(timeout=timeout)
        )

    async def get_spot_extended_balance(
        self, *, rebase_multiplier: str | None = None, account_id: str | None = None
    ) -> dict[str, Any]:
        """Get balances including credits, used credit and funds held for trading."""
        return await self._native_private(
            "get_spot_extended_balance",
            self._native_params(rebase_multiplier=rebase_multiplier, account_id=account_id),
        )

    async def get_futures_leverage_preferences(self) -> dict[str, Any]:
        """Get configured futures margin and leverage preferences."""
        return await self._native_private("get_futures_leverage_preferences", [])

    async def set_futures_leverage_preference(
        self,
        product_symbol: str,
        *,
        margin_mode: str,
        max_leverage: str | None = None,
    ) -> dict[str, Any]:
        """
        Set a contract's leverage preference; margin_mode is explicit.

        ``cross`` without ``max_leverage`` restores plain cross margin; ``cross`` with it keeps
        the position cross and floors its initial margin at ``1 / max_leverage``; ``isolated``
        requires ``max_leverage`` and isolates the position at it.
        """
        return await self._native_private(
            "set_futures_leverage_preference",
            self._native_params(
                product_symbol=product_symbol, margin_mode=margin_mode, maxLeverage=max_leverage
            ),
        )

    async def get_spot_trades_info(
        self,
        *,
        txid: str,
        trades: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        ledgers: bool | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/QueryTrades.

        Source: https://docs.kraken.com/api-reference/account-data/query-trades-info
        """
        return await self._native_private(
            "get_spot_trades_info",
            self._native_params(
                txid=txid,
                trades=trades,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                ledgers=ledgers,
            ),
        )

    async def get_futures_account_log_csv(self, *, conversion_details: bool | None = None) -> str:
        """

        GET /api/history/v3/accountlogcsv. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/account-log-csv

        """
        return await self._native_private(
            "get_futures_account_log_csv",
            self._native_params(conversion_details=conversion_details),
        )

    async def get_futures_account_log(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        from_account: int | None = None,
        to_account: int | None = None,
        sort: str | None = None,
        info: list[str] | None = None,
        count: int | None = None,
        conversion_details: bool | None = None,
    ) -> dict[str, Any]:
        """

        GET /api/history/v3/account-log. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/get-account-log

        """
        return await self._native_private(
            "get_futures_account_log",
            self._native_params(
                since=since,
                before=before,
                to=to_account,
                sort=sort,
                info=dumps(info) if info is not None else None,
                count=count,
                conversion_details=conversion_details,
                **{"from": from_account},
            ),
        )

    async def get_futures_execution_events(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
        product_symbol: str | None = None,
    ) -> dict[str, Any]:
        """

        GET /api/history/v3/executions. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/get-execution-events

        """
        return await self._native_private(
            "get_futures_execution_events",
            self._native_params(
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
                product_symbol=product_symbol,
            ),
        )

    async def get_futures_order_events(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
        product_symbol: str | None = None,
        opened: bool | None = None,
        closed: bool | None = None,
    ) -> dict[str, Any]:
        """

        GET /api/history/v3/orders. Use response headers for the continuation token; timestamps
        are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/get-order-events

        """
        return await self._native_private(
            "get_futures_order_events",
            self._native_params(
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
                product_symbol=product_symbol,
                opened=opened,
                closed=closed,
            ),
        )

    async def get_futures_position_events(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
        opened: bool | None = None,
        closed: bool | None = None,
        increased: bool | None = None,
        decreased: bool | None = None,
        reversed: bool | None = None,
        no_change: bool | None = None,
        trades: bool | None = None,
        funding_realization: bool | None = None,
        settlement: bool | None = None,
        product_symbol: str | None = None,
    ) -> dict[str, Any]:
        """

        GET /api/history/v3/positions. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/get-position-update-events

        """
        return await self._native_private(
            "get_futures_position_events",
            self._native_params(
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
                opened=opened,
                closed=closed,
                increased=increased,
                decreased=decreased,
                reversed=reversed,
                no_change=no_change,
                trades=trades,
                funding_realization=funding_realization,
                settlement=settlement,
                product_symbol=product_symbol,
            ),
        )

    async def get_futures_trigger_events(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
        product_symbol: str | None = None,
        opened: bool | None = None,
        closed: bool | None = None,
    ) -> dict[str, Any]:
        """

        GET /api/history/v3/triggers. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/api-reference/account-history/get-trigger-events

        """
        return await self._native_private(
            "get_futures_trigger_events",
            self._native_params(
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
                product_symbol=product_symbol,
                opened=opened,
                closed=closed,
            ),
        )

    async def get_futures_rest_transactions(
        self,
        *,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
    ) -> dict[str, Any]:
        """
        Kraken's record of the account's REST requests and their responses.

        GET /api/history/v3/resttransactions. Use response headers for the continuation token;
        timestamps are milliseconds.

        Source: https://docs.kraken.com/openapi/futures-history-rest.yaml (getRestTransactionEvents)

        """
        return await self._native_private(
            "get_futures_rest_transactions",
            self._native_params(
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
            ),
        )

    async def get_spot_deposit_addresses(
        self,
        *,
        asset: str,
        method: str,
        aclass: str | None = None,
        new_address: bool | None = None,
        amount: str | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/DepositAddresses. Legacy funding API: active but no longer updated.

        new_address=True creates a new deposit address; it is not a read-only request.

        Source: https://docs.kraken.com/api-reference/funding/get-deposit-addresses
        """
        return await self._native_private(
            "get_spot_deposit_addresses",
            self._native_params(
                asset=asset, method=method, aclass=aclass, new=new_address, amount=amount
            ),
        )

    async def get_spot_deposit_methods(
        self, *, asset: str, aclass: str | None = None, rebase_multiplier: str | None = None
    ) -> dict[str, Any]:
        """
        POST /0/private/DepositMethods. Legacy funding API: active but no longer updated.

        Source: https://docs.kraken.com/api-reference/funding/get-deposit-methods
        """
        return await self._native_private(
            "get_spot_deposit_methods",
            self._native_params(asset=asset, aclass=aclass, rebase_multiplier=rebase_multiplier),
        )

    async def get_spot_deposit_status(
        self,
        *,
        asset: str | None = None,
        aclass: str | None = None,
        method: str | None = None,
        start: str | None = None,
        end: str | None = None,
        cursor: str | bool | None = None,
        limit: int | None = None,
        rebase_multiplier: str | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/DepositStatus. Legacy funding API: active but no longer updated.

        Source: https://docs.kraken.com/api-reference/funding/get-status-of-recent-deposits
        """
        return await self._native_private(
            "get_spot_deposit_status",
            self._native_params(
                asset=asset,
                aclass=aclass,
                method=method,
                start=start,
                end=end,
                cursor=cursor,
                limit=limit,
                rebase_multiplier=rebase_multiplier,
            ),
        )

    async def get_spot_level3_orderbook(
        self, *, product_symbol: str, depth: int | None = None
    ) -> dict[str, Any]:
        """
        POST /0/private/Level3.

        Source: https://docs.kraken.com/api-reference/market-data/query-l3-order-book
        """
        return await self._native_private(
            "get_spot_level3_orderbook",
            self._native_params(product_symbol=product_symbol, depth=depth),
        )

    async def get_spot_api_key_info(self, *, otp: str | None = None) -> dict[str, Any]:
        """
        POST /0/private/GetApiKeyInfo.

        Source: https://docs.kraken.com/api-reference/account-data/get-api-key-info
        """
        return await self._native_private("get_spot_api_key_info", self._native_params(otp=otp))

    async def get_spot_credit_lines(
        self, *, rebase_multiplier: str | None = None, account_id: str | None = None
    ) -> dict[str, Any]:
        """
        POST /0/private/CreditLines.

        Source: https://docs.kraken.com/api-reference/account-data/get-credit-lines
        """
        return await self._native_private(
            "get_spot_credit_lines",
            self._native_params(rebase_multiplier=rebase_multiplier, account_id=account_id),
        )

    async def get_spot_order_amends(
        self, *, order_id: str, rebase_multiplier: str | None = None, account_id: str | None = None
    ) -> dict[str, Any]:
        """
        POST /0/private/OrderAmends.

        Source: https://docs.kraken.com/api-reference/account-data/get-order-amends
        """
        return await self._native_private(
            "get_spot_order_amends",
            self._native_params(
                order_id=order_id, rebase_multiplier=rebase_multiplier, account_id=account_id
            ),
        )

    async def get_spot_wallet_accounts(self) -> dict[str, Any]:
        """
        POST /0/private/ListWalletAccounts.

        Source: https://docs.kraken.com/api-reference/account-data/list-wallet-accounts
        """
        return await self._native_private("get_spot_wallet_accounts", self._native_params())

    async def get_spot_ledger_entries(
        self,
        *,
        ledger_ids: str,
        trades: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/QueryLedgers.

        Source: https://docs.kraken.com/api-reference/account-data/query-ledgers
        """
        return await self._native_private(
            "get_spot_ledger_entries",
            self._native_params(
                id=ledger_ids,
                trades=trades,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
            ),
        )

    async def get_futures_portfolio_margin_parameters(self) -> dict[str, Any]:
        """

        GET /derivatives/api/v3/portfolio-margining/parameters.

        Source:
        https://docs.kraken.com/api-reference/account-information/get-portfolio-margin-parameters

        """
        return await self._native_private(
            "get_futures_portfolio_margin_parameters", self._native_params()
        )

    async def get_futures_unwind_queue(self) -> dict[str, Any]:
        """

        GET /derivatives/api/v3/unwindqueue.

        Source:
        https://docs.kraken.com/api-reference/account-information/get-position-percentile-of-unwind-queue

        """
        return await self._native_private("get_futures_unwind_queue", self._native_params())

    async def get_futures_notifications(self) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/notifications.

        Source: https://docs.kraken.com/api-reference/general/get-notifications
        """
        return await self._native_private("get_futures_notifications", self._native_params())

    async def get_futures_self_trade_strategy(self) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/self-trade-strategy.

        Source: https://docs.kraken.com/api-reference/trading-settings/get-self-trade-strategy
        """
        return await self._native_private("get_futures_self_trade_strategy", self._native_params())

    async def set_futures_self_trade_strategy(self, *, strategy: str) -> dict[str, Any]:
        """
        PUT /derivatives/api/v3/self-trade-strategy.

        Source: https://docs.kraken.com/api-reference/trading-settings/update-self-trade-strategy
        """
        return await self._native_private(
            "set_futures_self_trade_strategy", self._native_params(strategy=strategy)
        )

    async def get_futures_trading_instruments(
        self, *, contract_types: list[str] | None = None
    ) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/trading/instruments.

        Source: https://docs.kraken.com/api-reference/instrument-details/get-trading-instruments
        """
        return await self._native_private(
            "get_futures_trading_instruments",
            self._native_params(
                contractType=dumps(contract_types) if contract_types is not None else None
            ),
        )

    async def get_futures_subaccount_trading_status(self, *, subaccount_uid: str) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/subaccount/{subaccountUid}/trading-enabled.

        Source: https://docs.kraken.com/api-reference/subaccounts/check-subaccount-trading-status
        """
        return await self._native_private(
            "get_futures_subaccount_trading_status",
            self._native_params(subaccountUid=subaccount_uid),
        )

    async def set_futures_subaccount_trading_status(
        self, *, subaccount_uid: str, trading_enabled: bool
    ) -> dict[str, Any]:
        """
        PUT /derivatives/api/v3/subaccount/{subaccountUid}/trading-enabled.

        Source: https://docs.kraken.com/api-reference/subaccounts/update-subaccount-trading-status
        """
        return await self._native_private(
            "set_futures_subaccount_trading_status",
            self._native_params(subaccountUid=subaccount_uid, tradingEnabled=trading_enabled),
        )

    async def delete_spot_export_report(self, *, id: str, report_action: str) -> dict[str, Any]:
        """
        POST /0/private/RemoveExport.

        Source: https://docs.kraken.com/api-reference/account-data/delete-export-report
        """
        return await self._native_private(
            "delete_spot_export_report", self._native_params(id=id, type=report_action)
        )

    async def get_spot_export_status(self, *, report: str) -> dict[str, Any]:
        """
        POST /0/private/ExportStatus.

        Source: https://docs.kraken.com/api-reference/account-data/get-export-report-status
        """
        return await self._native_private(
            "get_spot_export_status", self._native_params(report=report)
        )

    async def request_spot_export_report(
        self,
        *,
        report: str,
        description: str,
        format: str | None = None,
        fields: str | None = None,
        starttm: int | None = None,
        endtm: int | None = None,
    ) -> dict[str, Any]:
        """
        POST /0/private/AddExport.

        Source: https://docs.kraken.com/api-reference/account-data/request-export-report
        """
        return await self._native_private(
            "request_spot_export_report",
            self._native_params(
                report=report,
                format=format,
                description=description,
                fields=fields,
                starttm=starttm,
                endtm=endtm,
            ),
        )

    async def simulate_futures_portfolio(self, *, portfolio: dict[str, Any]) -> dict[str, Any]:
        """
        POST /derivatives/api/v3/portfolio-margining/simulate.

        Source:
        https://docs.kraken.com/api-reference/account-information/calculate-portfolio-margin-pnl-and-greeks
        """
        return await self._native_private(
            "simulate_futures_portfolio",
            self._native_params(json=encode_json(portfolio, separators=(",", ":"))),
        )

    async def simulate_futures_option_iv(self, *, request: dict[str, Any]) -> dict[str, Any]:
        """
        POST /derivatives/api/v3/portfolio-margining/simulate-iv.

        ``request`` is ``{"options": [{"instrument": ..., "price": ...}, ...]}`` with at most 500
        options. Kraken answers each option's IV at that price, or -1.0 when it cannot calculate
        one.

        Source: https://docs.kraken.com/openapi/futures-rest.yaml (simulateIv)
        """
        return await self._native_private(
            "simulate_futures_option_iv",
            self._native_params(json=encode_json(request, separators=(",", ":"))),
        )

    async def check_futures_api_key(self) -> dict[str, Any]:
        """
        GET /api/auth/v1/api-keys/v3/check.

        Source: https://docs.kraken.com/api-reference/api-keys/check-v3-api-key
        """
        return await self._native_private("check_futures_api_key", self._native_params())

    async def get_futures_pnl_preferences(self) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/pnlpreferences.

        Source: https://docs.kraken.com/api-reference/multi-collateral/get-pnl-currency-preferences
        """
        return await self._native_private("get_futures_pnl_preferences", self._native_params())

    async def set_futures_pnl_preference(
        self, *, pnl_preference: str, symbol: str | None = None
    ) -> dict[str, Any]:
        """
        PUT /derivatives/api/v3/pnlpreferences.

        Without symbol this sets the account-wide preference, which every market without its own
        preference follows; with symbol it sets that market's preference.

        Source: https://docs.kraken.com/api-reference/multi-collateral/set-pnl-currency-preference
        """
        return await self._native_private(
            "set_futures_pnl_preference",
            self._native_params(symbol=symbol, pnlPreference=pnl_preference),
        )

    async def delete_futures_pnl_preference(self, *, symbol: str | None = None) -> dict[str, Any]:
        """
        DELETE /derivatives/api/v3/pnlpreferences.

        Without symbol this removes the account-wide preference, so markets following it go back to
        the platform's currency; with symbol that market goes back to the account-wide preference.

        Source: https://docs.kraken.com/openapi/futures-rest.yaml (deletePnlCurrencyPreference)
        """
        return await self._native_private(
            "delete_futures_pnl_preference", self._native_params(symbol=symbol)
        )

    async def get_futures_options_mm_greek_limits(self) -> dict[str, Any]:
        """GET /derivatives/api/v3/options-mm-greek-limits."""
        return await self._native_private(
            "get_futures_options_mm_greek_limits", self._native_params()
        )

    async def set_futures_options_mm_greek_limits(
        self,
        *,
        currency: str,
        delta_limit: str | None = None,
        vega_limit: str | None = None,
    ) -> dict[str, Any]:
        """PUT /derivatives/api/v3/options-mm-greek-limits for one base currency."""
        return await self._native_private(
            "set_futures_options_mm_greek_limits",
            self._native_params(currency=currency, deltaLimit=delta_limit, vegaLimit=vega_limit),
        )

    async def delete_futures_options_mm_greek_limits(
        self, *, currency: str | None = None
    ) -> dict[str, Any]:
        """DELETE /derivatives/api/v3/options-mm-greek-limits; omit currency to clear all."""
        return await self._native_private(
            "delete_futures_options_mm_greek_limits", self._native_params(currency=currency)
        )

    async def get_futures_transfers(
        self, *, last_transfer_time: str | None = None
    ) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/transfers (deposits and withdrawals).

        Kraken deprecated this route and removes it on 30 November 2026.
        """
        return await self._native_private(
            "get_futures_transfers",
            self._native_params(lastTransferTime=last_transfer_time),
        )

    async def create_spot_subaccount(self, *, username: str, email: str) -> dict[str, Any]:
        """

        POST /0/private/CreateSubaccount. Requires an eligible institutional master account and
        Funds Withdraw permission.

        Source: https://docs.kraken.com/api-reference/subaccounts/create-subaccount

        """
        return await self._native_private(
            "create_spot_subaccount", self._native_params(username=username, email=email)
        )

    async def get_futures_subaccounts(self) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/subaccounts.

        Source: https://docs.kraken.com/api-reference/subaccounts/get-subaccounts
        """
        return await self._native_private("get_futures_subaccounts", self._native_params())

    async def retrieve_spot_export(self, id: str, packaging: str | None = None) -> bytes:
        """
        Download a completed Spot export as raw bytes.

        ``packaging="none"`` returns the CSV, TSV or PDF file itself; ``zip``, the default,
        returns an archive holding it. An export with no file inside is always a ZIP.
        """
        if self._native_client is None:
            raise RuntimeError("Kraken native client is required.")
        return await self._native_client.retrieve_spot_export_async(id, packaging)

    async def edit_spot_order(
        self,
        *,
        pair: str,
        txid: str,
        userref: int | None = None,
        volume: str | None = None,
        displayvol: str | None = None,
        asset_class: str | None = None,
        price: str | None = None,
        price2: str | None = None,
        oflags: str | None = None,
        deadline: str | None = None,
        cancel_response: bool | None = None,
        validate: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Legacy EditOrder cancels and replaces an order with a new txid and loses queue priority.

        Use amend_spot_order for in-place AmendOrder updates. Kraken stops EditOrder on
        2027-02-01.
        """
        return await self._native_private(
            "edit_spot_order",
            self._native_params(
                pair=pair,
                txid=txid,
                userref=userref,
                volume=volume,
                displayvol=displayvol,
                asset_class=asset_class,
                price=price,
                price2=price2,
                oflags=oflags,
                deadline=deadline,
                cancel_response=cancel_response,
                validate=validate,
            ),
        )

    async def get_affiliate_cpa_progress(self, *, iiban: str, otp: str | None = None) -> Any:  # noqa: ANN401
        """
        GET /affiliate/v1/cpa-progress for one IIBAN returned by daily activity.

        Source: https://docs.kraken.com/api-reference/affiliate/get-cpa-progress
        """
        return await self._native_private(
            "get_affiliate_cpa_progress", self._native_params(iiban=iiban, otp=otp)
        )

    async def get_affiliate_payout_history(
        self, *, cursor: str | None = None, limit: int | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /affiliate/v1/payout-history, newest first; pass next_cursor to page back.

        Source: https://docs.kraken.com/api-reference/affiliate/get-payout-history
        """
        return await self._native_private(
            "get_affiliate_payout_history",
            self._native_params(cursor=cursor, limit=limit, otp=otp),
        )

    async def get_affiliate_daily_activity(
        self,
        *,
        activity_date: str | None = None,
        iiban: str | None = None,
        start_date: str | None = None,
        end_date: str | None = None,
        all_users: bool | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /affiliate/v1/daily-activity.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/affiliate/get-daily-activity
        """
        return await self._native_private(
            "get_affiliate_daily_activity",
            self._native_params(
                activity_date=activity_date,
                iiban=iiban,
                start_date=start_date,
                end_date=end_date,
                all_users=all_users,
                cursor=cursor,
                limit=limit,
                otp=otp,
            ),
        )

    async def add_assignment_program(
        self,
        *,
        contract_type: str,
        accept_long: bool,
        accept_short: bool,
        time_frame: str,
        enabled: bool,
        contract: str | None = None,
        max_size: str | None = None,
        max_position: str | None = None,
        base_currency: str | None = None,
        quote_currency: str | None = None,
        cash_account_open_position_max_notional: str | None = None,
        minimum_profitability_per_assignment_long_bps: int | None = None,
        minimum_profitability_per_assignment_short_bps: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /derivatives/api/v3/assignmentprogram/add.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/assignment-program/add-assignment-preference
        """
        return await self._native_private(
            "add_assignment_program",
            self._native_params(
                contractType=contract_type,
                contract=contract,
                maxSize=max_size,
                maxPosition=max_position,
                acceptLong=accept_long,
                acceptShort=accept_short,
                timeFrame=time_frame,
                enabled=enabled,
                baseCurrency=base_currency,
                quoteCurrency=quote_currency,
                cashAccountOpenPositionMaxNotional=cash_account_open_position_max_notional,
                minimumProfitabilityPerAssignmentLongBps=minimum_profitability_per_assignment_long_bps,
                minimumProfitabilityPerAssignmentShortBps=minimum_profitability_per_assignment_short_bps,
            ),
        )

    async def delete_assignment_program(self, *, assignment_id: str) -> Any:  # noqa: ANN401
        """
        POST /derivatives/api/v3/assignmentprogram/delete.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/assignment-program/deletes-assignment-preference
        """
        return await self._native_private(
            "delete_assignment_program", self._native_params(id=assignment_id)
        )

    async def get_assignment_program_history(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/assignmentprogram/history.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/assignment-program/list-assignment-preferences-history
        """
        return await self._native_private("get_assignment_program_history", self._native_params())

    async def get_assignment_program_current(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/assignmentprogram/current.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/assignment-program/list-assignment-programs
        """
        return await self._native_private("get_assignment_program_current", self._native_params())

    async def add_spot_strategy(
        self,
        *,
        strategy_type: str,
        symbol: str,
        asset_class: str,
        side: str,
        volume: str,
        ordertype: str,
        expiretm: str,
        price: str | None = None,
        starttm: str | None = None,
        validate: bool | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/AddStrategy.

        Start a TWAP (strategy_type "twap", asset_class "forex") that executes volume evenly
        between starttm (default now) and expiretm as market or limit child orders. Both times
        take "+<seconds>" or a Unix time; expiretm is at least 60 seconds after starttm and at
        most 30 days ahead. price is required for ordertype "limit" and omitted for "market".
        validate=True checks the request without creating the strategy.
        Source: https://docs.kraken.com/api-reference/algo-trading/add-strategy
        """
        return await self._native_private(
            "add_spot_strategy",
            self._native_params(
                strategy_type=strategy_type,
                symbol=symbol,
                asset_class=asset_class,
                side=side,
                volume=volume,
                ordertype=ordertype,
                expiretm=expiretm,
                price=price,
                starttm=starttm,
                validate=validate,
            ),
        )

    async def cancel_spot_strategy(self, *, strategy_id: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/CancelStrategy.

        Stop a pending or open strategy (IDs start with "AS"); a child order already sent may
        still fill. Poll query_spot_strategies for the final status.
        Source: https://docs.kraken.com/api-reference/algo-trading/cancel-strategy
        """
        return await self._native_private(
            "cancel_spot_strategy", self._native_params(strategy_id=strategy_id)
        )

    async def get_spot_open_strategies(self, *, strategy_type: str | None = None) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOpenStrategies.

        Strategies with status pending or open.
        Source: https://docs.kraken.com/api-reference/algo-trading/get-open-strategies
        """
        return await self._native_private(
            "get_spot_open_strategies", self._native_params(strategy_type=strategy_type)
        )

    async def query_spot_strategies(self, *, strategy_ids: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/QueryStrategies.

        Look up strategies by a comma-separated list of up to 20 IDs; unknown IDs are left out.
        Source: https://docs.kraken.com/api-reference/algo-trading/query-strategies
        """
        return await self._native_private(
            "query_spot_strategies", self._native_params(strategy_ids=strategy_ids)
        )

    async def get_spot_closed_strategies(
        self,
        *,
        asset_class: str | None = None,
        strategy_type: str | None = None,
        status: str | None = None,
        start: int | None = None,
        end: int | None = None,
        query_time_mode: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetClosedStrategies.

        Closed, expired and cancelled strategies, up to limit (default and maximum 100) per page.
        Pass next_cursor back as cursor and repeat the same filters on every page.
        Source: https://docs.kraken.com/api-reference/algo-trading/get-closed-strategies
        """
        return await self._native_private(
            "get_spot_closed_strategies",
            self._native_params(
                asset_class=asset_class,
                strategy_type=strategy_type,
                status=status,
                start=start,
                end=end,
                query_time_mode=query_time_mode,
                limit=limit,
                cursor=cursor,
            ),
        )

    async def calculate_funding_fees(
        self,
        *,
        method_id: str,
        amount: str,
        fee_included: bool | None = None,
        withdrawal_fee_token: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/fees/{method_id}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/calculate-funding-fees
        """
        return await self._native_private(
            "calculate_funding_fees",
            self._native_params(
                method_id=method_id,
                amount=amount,
                fee_included=fee_included,
                withdrawal_fee_token=withdrawal_fee_token,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def claim_funding_deposit_address(
        self, *, body: dict[str, Any], account_id: str | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        PUT /funding/v1/deposit/address.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/claim-funding-deposit-address
        """
        return await self._native_private(
            "claim_funding_deposit_address",
            self._native_params(
                account_id=account_id,
                body=dumps(body, separators=(",", ":"), allow_nan=False),
                otp=otp,
            ),
        )

    async def create_funding_address(
        self, *, body: dict[str, Any], account_id: str | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        POST /funding/v1/addresses.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/create-funding-address
        """
        return await self._native_private(
            "create_funding_address",
            self._native_params(
                account_id=account_id,
                body=dumps(body, separators=(",", ":"), allow_nan=False),
                otp=otp,
            ),
        )

    async def delete_funding_address(
        self, *, address_id: str, account_id: str | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        DELETE /funding/v1/addresses/{id}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/delete-funding-address
        """
        return await self._native_private(
            "delete_funding_address",
            self._native_params(id=address_id, account_id=account_id, otp=otp),
        )

    async def get_funding_addresses(
        self,
        *,
        scope: dict[str, Any] | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/addresses.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-addresses
        """
        return await self._native_private(
            "get_funding_addresses",
            self._native_params(
                scope=dumps(scope, separators=(",", ":"), allow_nan=False)
                if scope is not None
                else None,
                cursor=cursor,
                limit=limit,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_assets(
        self,
        *,
        direction: str,
        asset_class: str | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/assets/{direction}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-assets
        """
        return await self._native_private(
            "get_funding_assets",
            self._native_params(
                direction=direction, asset_class=asset_class, account_id=account_id, otp=otp
            ),
        )

    async def get_funding_deposit_addresses(
        self,
        *,
        scope: dict[str, Any] | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        asset: dict[str, Any] | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v2/deposit/addresses.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-claimed-addresses-v2
        """
        return await self._native_private(
            "get_funding_deposit_addresses",
            self._native_params(
                scope=dumps(scope, separators=(",", ":"), allow_nan=False)
                if scope is not None
                else None,
                cursor=cursor,
                limit=limit,
                asset=dumps(asset, separators=(",", ":"), allow_nan=False)
                if asset is not None
                else None,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_deposit_limits(
        self,
        *,
        asset_class: str,
        asset: str,
        preferred_asset: dict[str, Any] | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/limits/deposit/{asset_class}/{asset}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-deposit-limits
        """
        return await self._native_private(
            "get_funding_deposit_limits",
            self._native_params(
                asset_class=asset_class,
                asset=asset,
                preferred_asset=dumps(preferred_asset, separators=(",", ":"), allow_nan=False)
                if preferred_asset is not None
                else None,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_deposits(
        self,
        *,
        asset: dict[str, Any] | None = None,
        scope: dict[str, Any] | None = None,
        status: dict[str, Any] | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/deposits.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query. The status.list encoding follows the official
        Python helper but is not verified live; status.range uses documented nested keys.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-deposits
        """
        return await self._native_private(
            "get_funding_deposits",
            self._native_params(
                asset=dumps(asset, separators=(",", ":"), allow_nan=False)
                if asset is not None
                else None,
                scope=dumps(scope, separators=(",", ":"), allow_nan=False)
                if scope is not None
                else None,
                status=dumps(status, separators=(",", ":"), allow_nan=False)
                if status is not None
                else None,
                cursor=cursor,
                limit=limit,
                start_time=start_time,
                end_time=end_time,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_methods(
        self,
        *,
        direction: str,
        asset: dict[str, Any] | None = None,
        rebase_multiplier: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/methods/{direction}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-methods
        """
        return await self._native_private(
            "get_funding_methods",
            self._native_params(
                direction=direction,
                asset=dumps(asset, separators=(",", ":"), allow_nan=False)
                if asset is not None
                else None,
                rebase_multiplier=rebase_multiplier,
                limit=limit,
                cursor=cursor,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_networks(
        self, *, account_id: str | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/networks.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-networks
        """
        return await self._native_private(
            "get_funding_networks", self._native_params(account_id=account_id, otp=otp)
        )

    async def update_funding_address(
        self,
        *,
        address_id: str,
        body: dict[str, Any],
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        PUT /funding/v1/addresses/{id}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/update-funding-address
        """
        return await self._native_private(
            "update_funding_address",
            self._native_params(
                id=address_id,
                account_id=account_id,
                body=dumps(body, separators=(",", ":"), allow_nan=False),
                otp=otp,
            ),
        )

    async def accept_rfq_offer(
        self, *, rfq_uid: str, bid_accepted: str | None = None, ask_accepted: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        POST /derivatives/api/v3/rfqs/open-rfqs/accept-offer/{rfqUid}.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/accept-an-offer-on-an-open-rfq
        """
        return await self._native_private(
            "accept_rfq_offer",
            self._native_params(rfqUid=rfq_uid, bidAccepted=bid_accepted, askAccepted=ask_accepted),
        )

    async def cancel_user_rfq(self, *, rfq_uid: str) -> Any:  # noqa: ANN401
        """
        DELETE /derivatives/api/v3/rfqs/open-rfqs/{rfqUid}.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/cancel-an-open-rfq
        """
        return await self._native_private("cancel_user_rfq", self._native_params(rfqUid=rfq_uid))

    async def cancel_rfq_offer(self, *, rfq_uid: str, offer_uid: str | None = None) -> Any:  # noqa: ANN401
        """
        DELETE /derivatives/api/v3/rfqs/cancel-offer/{rfqUid}.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/cancel-open-offer-on-open-rfq
        """
        return await self._native_private(
            "cancel_rfq_offer", self._native_params(rfqUid=rfq_uid, offerUid=offer_uid)
        )

    async def create_user_rfq(self, *, request: dict[str, Any]) -> Any:  # noqa: ANN401
        """
        POST /derivatives/api/v3/rfqs/open-rfqs.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/create-a-new-rfq
        """
        return await self._native_private(
            "create_user_rfq",
            self._native_params(json=encode_json(request, separators=(",", ":"), allow_nan=False)),
        )

    async def get_open_rfqs(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfqs.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/list-all-open-rfqs
        """
        return await self._native_private("get_open_rfqs", self._native_params())

    async def get_closed_rfq_offers(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfqs/closed-offers.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/list-offers-placed-by-the-account-on-closed-rfqs
        """
        return await self._native_private("get_closed_rfq_offers", self._native_params())

    async def get_open_rfq_offers(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfqs/open-offers.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/list-open-offers-on-open-rfqs
        """
        return await self._native_private("get_open_rfq_offers", self._native_params())

    async def get_open_rfqs_for_account(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfqs/open-rfqs.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/list-open-rfqs-for-account
        """
        return await self._native_private("get_open_rfqs_for_account", self._native_params())

    async def place_rfq_offer(
        self,
        *,
        rfq_uid: str,
        bid: str | None = None,
        ask: str | None = None,
        bid_side: str | None = None,
        ask_side: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /derivatives/api/v3/rfqs/place-offer/{rfqUid}.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/place-new-offer-on-an-open-rfq
        """
        return await self._native_private(
            "place_rfq_offer",
            self._native_params(
                rfqUid=rfq_uid, bid=bid, ask=ask, bidSide=bid_side, askSide=ask_side
            ),
        )

    async def get_rfq(self, *, rfq_uid: str) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfqs/{rfqUid}.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/rfqs/retrieve-a-single-rfq-open-or-recently-closed
        """
        return await self._native_private("get_rfq", self._native_params(rfqUid=rfq_uid))

    async def delete_rfq_assignment_max_leverage(self) -> Any:  # noqa: ANN401
        """
        DELETE /derivatives/api/v3/rfq-assignment/max-leverage.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/trading-settings/clear-the-off-book-max-leverage-cap
        """
        return await self._native_private(
            "delete_rfq_assignment_max_leverage", self._native_params()
        )

    async def get_rfq_assignment_max_leverage(self) -> Any:  # noqa: ANN401
        """
        GET /derivatives/api/v3/rfq-assignment/max-leverage.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/trading-settings/get-the-off-book-max-leverage-cap
        """
        return await self._native_private("get_rfq_assignment_max_leverage", self._native_params())

    async def update_rfq_assignment_max_leverage(self, *, max_leverage: str) -> Any:  # noqa: ANN401
        """
        PUT /derivatives/api/v3/rfq-assignment/max-leverage.

        Requires the corresponding account permission.
        Source: https://docs.kraken.com/api-reference/trading-settings/set-the-off-book-max-leverage-cap
        """
        return await self._native_private(
            "update_rfq_assignment_max_leverage", self._native_params(maxLeverage=max_leverage)
        )
