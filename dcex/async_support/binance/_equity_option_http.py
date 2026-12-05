"""Binance Stock Option Trading methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class EquityOptionHTTP(AccountHTTP, MarketHTTP):
    """US stock options; orders, cancels and exercises change account state."""

    async def get_equity_option_expirations(
        self,
        *,
        underlying_symbol: str,
    ) -> Any:  # noqa: ANN401
        """
        Option Expirations (MARKET_DATA).

        GET /sapi/v1/equity/option/market/expirations.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/market-data#option-expirations
        """
        return await self._native_public(
            "get_equity_option_expirations", self._params(underlyingSymbol=underlying_symbol)
        )

    async def get_equity_option_contracts(
        self,
        *,
        underlying_symbol: str,
        expiration_date: str,
        root_symbol: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Contracts (MARKET_DATA).

        GET /sapi/v1/equity/option/market/contracts. expirationDate is YYYY-MM-DD, as Option
        Expirations returns it.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/market-data#option-contracts
        """
        return await self._native_public(
            "get_equity_option_contracts",
            self._params(
                underlyingSymbol=underlying_symbol,
                expirationDate=expiration_date,
                rootSymbol=root_symbol,
            ),
        )

    async def get_equity_option_exchange_info(
        self,
        *,
        symbol: str,
    ) -> Any:  # noqa: ANN401
        """
        Option Exchange Info (MARKET_DATA).

        GET /sapi/v1/equity/option/market/exchangeInfo. symbol is the OCC contract symbol
        (NVDA260930C00100000), sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/market-data#option-exchange-info
        """
        return await self._native_public(
            "get_equity_option_exchange_info", self._params(symbol=symbol)
        )

    async def place_equity_option_order(
        self,
        *,
        symbol: str,
        side: str,
        quantity: str,
        price: str,
        quote_asset: str | None = None,
        position_intent: str | None = None,
        time_in_force: str | None = None,
        wallet_type: str | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Place Option Order (TRADE).

        POST /sapi/v1/equity/option/order/place. A DAY limit order. positionIntent must match side
        (BUY_* with BUY, SELL_* with SELL); pass it for SELL_TO_OPEN and BUY_TO_CLOSE. quantity is a
        whole number of contracts and price is at least 0.01. clientOrderId takes 32 to 36 letters,
        digits, '-' and '_'. symbol is the OCC contract symbol (NVDA260930C00100000), sent as
        written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/trade#place-option-order
        """
        return await self._native_private(
            "place_equity_option_order",
            self._params(
                symbol=symbol,
                side=side,
                quantity=quantity,
                price=price,
                quoteAsset=quote_asset,
                positionIntent=position_intent,
                timeInForce=time_in_force,
                walletType=wallet_type,
                clientOrderId=client_order_id,
                recvWindow=recv_window,
            ),
        )

    async def cancel_equity_option_order(
        self,
        *,
        order_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Cancel Option Order (TRADE).

        POST /sapi/v1/equity/option/order/cancel. The orderId of a stock order cancels that order
        too.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/trade#cancel-option-order
        """
        return await self._native_private(
            "cancel_equity_option_order", self._params(orderId=order_id, recvWindow=recv_window)
        )

    async def cancel_all_equity_option_orders(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Cancel All Option Orders (TRADE).

        POST /sapi/v1/equity/option/order/cancel-all. Also cancels open stock orders: cancel-all is
        account-level at the broker.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/trade#cancel-all-option-orders
        """
        return await self._native_private(
            "cancel_all_equity_option_orders", self._params(recvWindow=recv_window)
        )

    async def exercise_equity_option(
        self,
        *,
        symbol: str,
        quantity: str,
        quote_asset: str | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit Option Exercise (TRADE).

        POST /sapi/v1/equity/option/exercise/submit. Exercises a long position asynchronously.
        quantity is a whole number of contracts, at most availableQty. clientOrderId takes 32 to 36
        letters, digits, '-' and '_'. symbol is the OCC contract symbol (NVDA260930C00100000), sent
        as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/trade#submit-option-exercise
        """
        return await self._native_private(
            "exercise_equity_option",
            self._params(
                symbol=symbol,
                quantity=quantity,
                quoteAsset=quote_asset,
                clientOrderId=client_order_id,
                recvWindow=recv_window,
            ),
        )

    async def get_open_equity_option_orders(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Current Open Option Orders (USER_DATA).

        GET /sapi/v1/equity/option/order/open-orders.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#current-open-option-orders
        """
        return await self._native_private(
            "get_open_equity_option_orders", self._params(recvWindow=recv_window)
        )

    async def get_equity_option_order_history(
        self,
        *,
        start_time: int,
        end_time: int,
        underlying_symbol: str | None = None,
        side: str | None = None,
        order_status: str | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Order History (USER_DATA).

        GET /sapi/v1/equity/option/order/history. A window over 180 days is cut to the 180 days
        before endTime. size is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-order-history
        """
        return await self._native_private(
            "get_equity_option_order_history",
            self._params(
                startTime=start_time,
                endTime=end_time,
                underlyingSymbol=underlying_symbol,
                side=side,
                orderStatus=order_status,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_equity_option_order_detail(
        self,
        *,
        order_id: str | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Order Detail (USER_DATA).

        GET /sapi/v1/equity/option/order/detail. Send orderId or clientOrderId; orderId wins when
        both are sent.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-order-detail
        """
        return await self._native_private(
            "get_equity_option_order_detail",
            self._params(orderId=order_id, clientOrderId=client_order_id, recvWindow=recv_window),
        )

    async def get_equity_option_trade_history(
        self,
        *,
        start_time: int,
        end_time: int,
        underlying_symbol: str | None = None,
        side: str | None = None,
        order_id: str | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Trade History (USER_DATA).

        GET /sapi/v1/equity/option/trade/history. size is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-trade-history
        """
        return await self._native_private(
            "get_equity_option_trade_history",
            self._params(
                startTime=start_time,
                endTime=end_time,
                underlyingSymbol=underlying_symbol,
                side=side,
                orderId=order_id,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_equity_option_positions(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Positions (USER_DATA).

        GET /sapi/v1/equity/option/position. free and locked are negative for short positions.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-positions
        """
        return await self._native_private(
            "get_equity_option_positions", self._params(recvWindow=recv_window)
        )

    async def get_exercisable_equity_options(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Exercisable Options (USER_DATA).

        GET /sapi/v1/equity/option/exercise/exercisable.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#exercisable-options
        """
        return await self._native_private(
            "get_exercisable_equity_options", self._params(recvWindow=recv_window)
        )

    async def get_equity_option_exercise_detail(
        self,
        *,
        tran_id: int | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Exercise Detail (USER_DATA).

        GET /sapi/v1/equity/option/exercise/detail. Send tranId or clientOrderId; clientOrderId wins
        when both are sent.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-exercise-detail
        """
        return await self._native_private(
            "get_equity_option_exercise_detail",
            self._params(tranId=tran_id, clientOrderId=client_order_id, recvWindow=recv_window),
        )

    async def get_equity_option_exercise_history(
        self,
        *,
        status: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Exercise History (USER_DATA).

        GET /sapi/v1/equity/option/exercise/history. size is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-exercise-history
        """
        return await self._native_private(
            "get_equity_option_exercise_history",
            self._params(
                status=status,
                startTime=start_time,
                endTime=end_time,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_equity_option_settlement_events(
        self,
        *,
        underlying_symbol: str | None = None,
        symbol: str | None = None,
        event_type: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        last_id: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Settlement Event History (USER_DATA).

        GET /sapi/v1/equity/option/event/history. Pass nextLastId as lastId for the next page. size
        is at most 100. symbol is the OCC contract symbol (NVDA260930C00100000), sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-settlement-event-history
        """
        return await self._native_private(
            "get_equity_option_settlement_events",
            self._params(
                underlyingSymbol=underlying_symbol,
                symbol=symbol,
                eventType=event_type,
                startTime=start_time,
                endTime=end_time,
                lastId=last_id,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_equity_option_settlement_event_detail(
        self,
        *,
        event_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Option Settlement Event Detail (USER_DATA).

        GET /sapi/v1/equity/option/event/detail.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data#option-settlement-event-detail
        """
        return await self._native_private(
            "get_equity_option_settlement_event_detail",
            self._params(eventId=event_id, recvWindow=recv_window),
        )

    async def create_or_renew_equity_option_listen_key(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Create / Renew Listen Key (USER_STREAM).

        POST /sapi/v1/equity/option/listenKey. The key is shared with the stock streams. Sent with
        the API key, timestamp and recvWindow but no signature, as documented.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-stock-option-trading/api/rest-api/user-data-streams#create-renew-listen-key
        """
        return await self._native_private(
            "create_or_renew_equity_option_listen_key", self._params(recvWindow=recv_window)
        )
