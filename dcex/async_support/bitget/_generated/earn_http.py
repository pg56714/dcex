"""Generated bitget earn HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedEarnHTTP(MarketHTTP):
    """Earn API methods."""

    async def get_cash_plus_subscribe_info(self) -> dict[str, Any]:
        """
        Get Cash+ Subscribe Info.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-subscribe-info
        """
        return await self._native_private("get_cash_plus_subscribe_info", self._native_params(**{}))

    async def cash_plus_subscribe(
        self,
        *,
        product_sub_id: str,
        amount: str | int,
        account_type: str | None = None,
        idempotent_no: str | None = None,
    ) -> dict[str, Any]:
        """
        Cash+ Subscribe.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#cash-subscribe
        """
        return await self._native_private(
            "cash_plus_subscribe",
            self._native_params(
                **{
                    "productSubId": product_sub_id,
                    "amount": amount,
                    "accountType": account_type,
                    "idempotentNo": idempotent_no,
                }
            ),
        )

    async def get_cash_plus_subscribe_result(self, *, order_id: str) -> dict[str, Any]:
        """
        Get Cash+ Subscribe Result.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-subscribe-result
        """
        return await self._native_private(
            "get_cash_plus_subscribe_result", self._native_params(**{"orderId": order_id})
        )

    async def get_cash_plus_redeem_info(self) -> dict[str, Any]:
        """
        Get Cash+ Redeem Info.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-redeem-info
        """
        return await self._native_private("get_cash_plus_redeem_info", self._native_params(**{}))

    async def cash_plus_redeem(
        self, *, product_sub_id: str, amount: str, account_type: str | None = None
    ) -> dict[str, Any]:
        """
        Cash+ Redeem.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#cash-redeem
        """
        return await self._native_private(
            "cash_plus_redeem",
            self._native_params(
                **{"productSubId": product_sub_id, "amount": amount, "accountType": account_type}
            ),
        )

    async def get_cash_plus_redeem_result(self, *, order_id: str) -> dict[str, Any]:
        """
        Get Cash+ Redeem Result.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-redeem-result
        """
        return await self._native_private(
            "get_cash_plus_redeem_result", self._native_params(**{"orderId": order_id})
        )

    async def get_cash_plus_positions(self) -> dict[str, Any]:
        """
        Get Cash+ Positions.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-positions
        """
        return await self._native_private("get_cash_plus_positions", self._native_params(**{}))

    async def get_cash_plus_history_orders(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        record_type: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Cash+ History Orders.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/cashplus#get-cash-history-orders
        """
        return await self._native_private(
            "get_cash_plus_history_orders",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "recordType": record_type,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def get_savings_product(
        self, *, coin: str | None = None, filter: str | None = None
    ) -> dict[str, Any]:
        """
        Get Simple Earn Product List.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#get-savings-product-list
        """
        return await self._native_private(
            "get_savings_product", self._native_params(**{"coin": coin, "filter": filter})
        )

    async def get_savings_account(self) -> dict[str, Any]:
        """
        Simple Earn Account.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-account
        """
        return await self._native_private("get_savings_account", self._native_params(**{}))

    async def get_savings_assets(
        self,
        *,
        period_type: str,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Simple Earn Assets.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-assets
        """
        return await self._native_private(
            "get_savings_assets",
            self._native_params(
                **{
                    "periodType": period_type,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def get_savings_records(
        self,
        *,
        period_type: str,
        coin: str | None = None,
        order_type: str | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Simple Earn Records.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-records
        """
        return await self._native_private(
            "get_savings_records",
            self._native_params(
                **{
                    "periodType": period_type,
                    "coin": coin,
                    "orderType": order_type,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def get_savings_subscribe_info(
        self, *, product_id: str, period_type: str
    ) -> dict[str, Any]:
        """
        Simple Earn Subscription Detail.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-subscription-detail
        """
        return await self._native_private(
            "get_savings_subscribe_info",
            self._native_params(**{"productId": product_id, "periodType": period_type}),
        )

    async def savings_subscribe(
        self, *, product_id: str, period_type: str, amount: str
    ) -> dict[str, Any]:
        """
        Subscribe Simple Earn.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#subscribe-savings
        """
        return await self._native_private(
            "savings_subscribe",
            self._native_params(
                **{"productId": product_id, "periodType": period_type, "amount": amount}
            ),
        )

    async def get_savings_subscribe_result(
        self, *, order_id: str, period_type: str
    ) -> dict[str, Any]:
        """
        Simple Earn Subscription Result.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-subscription-result
        """
        return await self._native_private(
            "get_savings_subscribe_result",
            self._native_params(**{"orderId": order_id, "periodType": period_type}),
        )

    async def savings_redeem(
        self, *, product_id: str, period_type: str, amount: str, order_id: str | None = None
    ) -> dict[str, Any]:
        """
        Redeem Simple Earn.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#redeem-savings
        """
        return await self._native_private(
            "savings_redeem",
            self._native_params(
                **{
                    "productId": product_id,
                    "periodType": period_type,
                    "amount": amount,
                    "orderId": order_id,
                }
            ),
        )

    async def get_savings_redeem_result(self, *, order_id: str, period_type: str) -> dict[str, Any]:
        """
        Simple Earn Redemption Results.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/savings#savings-redemption-results
        """
        return await self._native_private(
            "get_savings_redeem_result",
            self._native_params(**{"orderId": order_id, "periodType": period_type}),
        )

    async def get_sharkfin_product(
        self, *, coin: str, limit: str | None = None, cursor: str | None = None
    ) -> dict[str, Any]:
        """
        Get Sharkfin Products.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#get-sharkfin-products
        """
        return await self._native_private(
            "get_sharkfin_product",
            self._native_params(**{"coin": coin, "limit": limit, "cursor": cursor}),
        )

    async def get_sharkfin_account(self) -> dict[str, Any]:
        """
        SharkFin Account.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#sharkfin-account
        """
        return await self._native_private("get_sharkfin_account", self._native_params(**{}))

    async def get_sharkfin_assets(
        self,
        *,
        status: str,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        SharkFin Assets.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#sharkfin-assets
        """
        return await self._native_private(
            "get_sharkfin_assets",
            self._native_params(
                **{
                    "status": status,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def get_sharkfin_records(
        self,
        *,
        type_: str,
        coin: str | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        SharkFin Records.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#sharkfin-records
        """
        return await self._native_private(
            "get_sharkfin_records",
            self._native_params(
                **{
                    "type": type_,
                    "coin": coin,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def get_sharkfin_subscribe_info(self, *, product_id: str) -> dict[str, Any]:
        """
        SharkFin Subscription Detail.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#sharkfin-subscription-detail
        """
        return await self._native_private(
            "get_sharkfin_subscribe_info", self._native_params(**{"productId": product_id})
        )

    async def sharkfin_subscribe(self, *, product_id: str, amount: str) -> dict[str, Any]:
        """
        Subscribe SharkFin.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#subscribe-sharkfin
        """
        return await self._native_private(
            "sharkfin_subscribe", self._native_params(**{"productId": product_id, "amount": amount})
        )

    async def get_sharkfin_subscribe_result(self, *, order_id: str) -> dict[str, Any]:
        """
        SharkFin Subscription Result.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/earn/sharkfin#sharkfin-subscription-result
        """
        return await self._native_private(
            "get_sharkfin_subscribe_result", self._native_params(**{"orderId": order_id})
        )
