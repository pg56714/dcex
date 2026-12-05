"""Binance HK Stocks Trading methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class HkEquityHTTP(AccountHTTP, MarketHTTP):
    """HK Stocks Trading; orders, mint, redeem and the disclaimer change account state."""

    async def get_hk_equity_exchange_info(
        self,
        *,
        symbol: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Exchange Info (MARKET_DATA).

        GET /sapi/v1/equity-hk/market/exchangeInfo. symbol is the HKEX ticker (five digits, for
        example 00700), sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-data#exchange-info
        """
        return await self._native_public("get_hk_equity_exchange_info", self._params(symbol=symbol))

    async def get_hk_equity_tokenized_assets(self) -> Any:  # noqa: ANN401
        """
        Tokenized Assets (MARKET_DATA).

        GET /sapi/v1/equity-hk/market/tokenized-assets.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-data#tokenized-assets
        """
        return await self._native_public("get_hk_equity_tokenized_assets", self._params())

    async def get_hk_equity_quote(
        self,
        *,
        symbol: str,
    ) -> Any:  # noqa: ANN401
        """
        Latest Quote (MARKET_DATA).

        GET /sapi/v1/equity-hk/market/quote. symbol takes up to 100 comma-separated HKEX tickers
        (00700,03968), sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-data#latest-quote
        """
        return await self._native_public("get_hk_equity_quote", self._params(symbol=symbol))

    async def get_hk_equity_fx_rates(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        FX Rate (MARKET_DATA).

        GET /sapi/v1/equity-hk/fx/rate. Pick a rate by quoteAsset, not by position. Sent with the
        API key, timestamp and recvWindow but no signature, as documented.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-data#fx-rate
        """
        return await self._native_private(
            "get_hk_equity_fx_rates", self._params(recvWindow=recv_window)
        )

    async def get_hk_equity_depth(
        self,
        *,
        symbol: str,
    ) -> Any:  # noqa: ANN401
        """
        Depth Snapshot (L2) (MARKET_DATA).

        GET /sapi/v1/equity-hk/market/depth. Open to whitelisted market makers only (-99020
        otherwise). symbol is the HKEX ticker (five digits, for example 00700), sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-data#depth-snapshot
        """
        return await self._native_public("get_hk_equity_depth", self._params(symbol=symbol))

    async def place_hk_equity_order(
        self,
        *,
        symbol: str,
        side: str,
        order_type: str,
        quantity: str,
        quote_asset: str | None = None,
        price: str | None = None,
        stop_price: str | None = None,
        time_in_force: str | None = None,
        trading_session: str | None = None,
        wallet_type: str | None = None,
        tokenize: bool | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Place Order (TRADE).

        POST /sapi/v1/equity-hk/order/place. price is required for LIMIT, STOP_LOSS_LIMIT and
        TAKE_PROFIT_LIMIT and not taken by MARKET; stopPrice is taken only by the two stop-limit
        types; tradingSession only by LIMIT; MARKET cannot be GTC. A stop-limit BUY needs price >=
        stopPrice and a SELL price <= stopPrice. Prices take at most 2 decimals and quantity is a
        whole number of shares. MARKET orders are not open yet (670472). clientOrderId takes at most
        20 letters, digits, '-' and '_'. symbol is the HKEX ticker (five digits, for example 00700),
        sent as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#place-order
        """
        return await self._native_private(
            "place_hk_equity_order",
            self._params(
                symbol=symbol,
                side=side,
                orderType=order_type,
                quantity=quantity,
                quoteAsset=quote_asset,
                price=price,
                stopPrice=stop_price,
                timeInForce=time_in_force,
                tradingSession=trading_session,
                walletType=wallet_type,
                tokenize=tokenize,
                clientOrderId=client_order_id,
                recvWindow=recv_window,
            ),
        )

    async def preview_hk_equity_order(
        self,
        *,
        symbol: str,
        side: str,
        order_type: str,
        quantity: str,
        quote_asset: str | None = None,
        price: str | None = None,
        stop_price: str | None = None,
        time_in_force: str | None = None,
        trading_session: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Preview (USER_DATA).

        GET /sapi/v1/equity-hk/order/preview. Takes the parameters and combination rules of placing
        an order. price is required for LIMIT, STOP_LOSS_LIMIT and TAKE_PROFIT_LIMIT and not taken
        by MARKET; stopPrice is taken only by the two stop-limit types; tradingSession only by
        LIMIT; MARKET cannot be GTC. A stop-limit BUY needs price >= stopPrice and a SELL price <=
        stopPrice. Prices take at most 2 decimals and quantity is a whole number of shares. MARKET
        orders are not open yet (670472).

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#order-preview
        """
        return await self._native_private(
            "preview_hk_equity_order",
            self._params(
                symbol=symbol,
                side=side,
                orderType=order_type,
                quantity=quantity,
                quoteAsset=quote_asset,
                price=price,
                stopPrice=stop_price,
                timeInForce=time_in_force,
                tradingSession=trading_session,
                recvWindow=recv_window,
            ),
        )

    async def get_hk_equity_max_buy_quantity(
        self,
        *,
        symbol: str,
        order_type: str,
        price: str,
        balance: str,
        quote_asset: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Max Buy Quantity (USER_DATA).

        GET /sapi/v1/equity-hk/order/max-quantity. price takes at most 2 decimals; balance is the
        money to spend, at least 0. symbol is the HKEX ticker (five digits, for example 00700), sent
        as written.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#max-buy-quantity
        """
        return await self._native_private(
            "get_hk_equity_max_buy_quantity",
            self._params(
                symbol=symbol,
                orderType=order_type,
                price=price,
                balance=balance,
                quoteAsset=quote_asset,
                recvWindow=recv_window,
            ),
        )

    async def cancel_hk_equity_order(
        self,
        *,
        order_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Cancel Order (TRADE).

        POST /sapi/v1/equity-hk/order/cancel.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#cancel-order
        """
        return await self._native_private(
            "cancel_hk_equity_order", self._params(orderId=order_id, recvWindow=recv_window)
        )

    async def cancel_all_hk_equity_orders(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Cancel All Orders (TRADE).

        POST /sapi/v1/equity-hk/order/cancel-all.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#cancel-all-orders
        """
        return await self._native_private(
            "cancel_all_hk_equity_orders", self._params(recvWindow=recv_window)
        )

    async def get_open_hk_equity_orders(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Current Open Orders (USER_DATA).

        GET /sapi/v1/equity-hk/order/open-orders.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#current-open-orders
        """
        return await self._native_private(
            "get_open_hk_equity_orders", self._params(recvWindow=recv_window)
        )

    async def get_hk_equity_order_history(
        self,
        *,
        start_time: int,
        end_time: int,
        symbol: str | None = None,
        order_type: str | None = None,
        side: str | None = None,
        order_status: str | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order History (USER_DATA).

        GET /sapi/v1/equity-hk/order/history. A window over 180 days is cut to the 180 days before
        endTime. size is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#order-history
        """
        return await self._native_private(
            "get_hk_equity_order_history",
            self._params(
                startTime=start_time,
                endTime=end_time,
                symbol=symbol,
                orderType=order_type,
                side=side,
                orderStatus=order_status,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_hk_equity_order_detail(
        self,
        *,
        order_id: str | None = None,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Order Detail (USER_DATA).

        GET /sapi/v1/equity-hk/order/detail. Send orderId or clientOrderId; orderId wins when both
        are sent.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#order-detail
        """
        return await self._native_private(
            "get_hk_equity_order_detail",
            self._params(orderId=order_id, clientOrderId=client_order_id, recvWindow=recv_window),
        )

    async def get_hk_equity_trade_history(
        self,
        *,
        start_time: int,
        end_time: int,
        symbol: str | None = None,
        side: str | None = None,
        order_id: str | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Trade History (USER_DATA).

        GET /sapi/v1/equity-hk/trade/history. size is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/trade#trade-history
        """
        return await self._native_private(
            "get_hk_equity_trade_history",
            self._params(
                startTime=start_time,
                endTime=end_time,
                symbol=symbol,
                side=side,
                orderId=order_id,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def mint_hk_equity_token(
        self,
        *,
        underlying_asset: str,
        underlying_asset_amount: str,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Mint Tokenized Asset (TRADE).

        POST /sapi/v1/equity-hk/tokenized/mint. underlyingAssetAmount is a whole number of shares
        above 0.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/tokenized#mint-tokenized-asset
        """
        return await self._native_private(
            "mint_hk_equity_token",
            self._params(
                underlyingAsset=underlying_asset,
                underlyingAssetAmount=underlying_asset_amount,
                clientOrderId=client_order_id,
                recvWindow=recv_window,
            ),
        )

    async def redeem_hk_equity_token(
        self,
        *,
        tokenized_asset: str,
        tokenized_asset_amount: str,
        client_order_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Redeem Tokenized Asset (TRADE).

        POST /sapi/v1/equity-hk/tokenized/redeem. tokenizedAssetAmount is the whole number of shares
        to receive; the fee is debited on top.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/tokenized#redeem-tokenized-asset
        """
        return await self._native_private(
            "redeem_hk_equity_token",
            self._params(
                tokenizedAsset=tokenized_asset,
                tokenizedAssetAmount=tokenized_asset_amount,
                clientOrderId=client_order_id,
                recvWindow=recv_window,
            ),
        )

    async def get_hk_equity_convert_status(
        self,
        *,
        convert_type: str,
        client_order_id: str | None = None,
        tran_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Convert Status (USER_DATA).

        GET /sapi/v1/equity-hk/tokenized/convert-status. Send exactly one of clientOrderId and
        tranId.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/tokenized#convert-status
        """
        return await self._native_private(
            "get_hk_equity_convert_status",
            self._params(
                convertType=convert_type,
                clientOrderId=client_order_id,
                tranId=tran_id,
                recvWindow=recv_window,
            ),
        )

    async def get_hk_equity_convert_history(
        self,
        *,
        start_time: int | None = None,
        end_time: int | None = None,
        from_id: int | None = None,
        limit: int | None = None,
        symbol: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Convert History (USER_DATA).

        GET /sapi/v1/equity-hk/tokenized/history. symbol takes a ticker (03968) or a tokenized asset
        code (03968B). limit is at most 100.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/tokenized#convert-history
        """
        return await self._native_private(
            "get_hk_equity_convert_history",
            self._params(
                startTime=start_time,
                endTime=end_time,
                fromId=from_id,
                limit=limit,
                symbol=symbol,
                recvWindow=recv_window,
            ),
        )

    async def sign_hk_equity_disclaimer(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Sign Disclaimer (USER_DATA).

        POST /sapi/v1/equity-hk/account/disclaimer. Signing opens the Hong Kong broker account and
        is required before trading.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/account#sign-disclaimer
        """
        return await self._native_private(
            "sign_hk_equity_disclaimer", self._params(recvWindow=recv_window)
        )

    async def create_or_renew_hk_equity_listen_key(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Create / Renew Listen Key (USER_STREAM).

        POST /sapi/v1/equity-hk/listenKey. The key is shared with the US stock and option streams.
        Sent with the API key, timestamp and recvWindow but no signature, as documented.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/user-data-streams#create-renew-listen-key
        """
        return await self._native_private(
            "create_or_renew_hk_equity_listen_key", self._params(recvWindow=recv_window)
        )

    async def create_hk_equity_market_stream_token(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Issue Market Stream Token (USER_STREAM).

        POST /sapi/v1/equity-hk/wss-token. expiresIn is the remaining seconds, not a timestamp. Sent
        with the API key, timestamp and recvWindow but no signature, as documented.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-hk-stocks-trading/api/rest-api/market-streams#issue-market-stream-token
        """
        return await self._native_private(
            "create_hk_equity_market_stream_token", self._params(recvWindow=recv_window)
        )
