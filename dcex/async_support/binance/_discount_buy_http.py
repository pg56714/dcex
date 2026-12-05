"""Binance Discount Buy methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class DiscountBuyHTTP(AccountHTTP, MarketHTTP):
    """Discount Buy products and positions; subscribing changes account state."""

    async def get_discount_buy_products(
        self,
        *,
        page_size: int,
        page_index: int,
        target_asset: str | None = None,
        invest_asset: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Discount Buy product list.

        GET /sapi/v1/accumulator/product/list. The schema lists no API key and no signature for this
        route.

        Source:
        https://developers.binance.com/en/docs/catalog/investment-and-services-discount-buy/api/rest-api/market-data#get-discount-buy-product-list
        """
        return await self._native_public(
            "get_discount_buy_products",
            self._params(
                pageSize=page_size,
                pageIndex=page_index,
                targetAsset=target_asset,
                investAsset=invest_asset,
                recvWindow=recv_window,
            ),
        )

    async def get_discount_buy_accounts(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Check Discount Buy accounts (USER_DATA).

        GET /sapi/v1/accumulator/product/sum-holding.

        Source:
        https://developers.binance.com/en/docs/catalog/investment-and-services-discount-buy/api/rest-api/trade#check-discount-buy-accounts
        """
        return await self._native_private(
            "get_discount_buy_accounts", self._params(recvWindow=recv_window)
        )

    async def get_discount_buy_positions(
        self,
        *,
        page_size: int,
        page_index: int,
        status: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Discount Buy positions (USER_DATA).

        GET /sapi/v1/accumulator/product/position/list.

        Source:
        https://developers.binance.com/en/docs/catalog/investment-and-services-discount-buy/api/rest-api/trade#get-discount-buy-positions
        """
        return await self._native_private(
            "get_discount_buy_positions",
            self._params(
                pageSize=page_size, pageIndex=page_index, status=status, recvWindow=recv_window
            ),
        )

    async def subscribe_discount_buy_products(
        self,
        *,
        project_id: int,
        order_id: str,
        deposit_amount: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Subscribe Discount Buy products (USER_DATA).

        POST /sapi/v1/accumulator/product/subscribe. projectId and orderId come from
        get_discount_buy_products.

        Source:
        https://developers.binance.com/en/docs/catalog/investment-and-services-discount-buy/api/rest-api/trade#subscribe-discount-buy-products
        """
        return await self._native_private(
            "subscribe_discount_buy_products",
            self._params(
                projectId=project_id,
                orderId=order_id,
                depositAmount=deposit_amount,
                recvWindow=recv_window,
            ),
        )
