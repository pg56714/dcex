"""Generated bitget loan HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedLoanHTTP(MarketHTTP):
    """Loan API methods."""

    async def margin_borrow_fixed_loan_borrow(
        self, *, coin: str, amount: str, term: str, auto_to_floating: str | None = None
    ) -> dict[str, Any]:
        """
        Fixed-rate Loan Borrow.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#fixed-rate-loan-borrow
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_borrow",
            self._native_params(
                **{"coin": coin, "amount": amount, "term": term, "autoToFloating": auto_to_floating}
            ),
        )

    async def margin_borrow_fixed_loan_get_orders(
        self, *, order_id: str | None = None, coin: str | None = None, status: str | None = None
    ) -> dict[str, Any]:
        """
        Get Fixed-rate Loan Orders.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#get-fixed-rate-loan-orders
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_get_orders",
            self._native_params(**{"orderId": order_id, "coin": coin, "status": status}),
        )

    async def margin_borrow_fixed_loan_get_history_orders(
        self,
        *,
        order_id: str | None = None,
        coin: str | None = None,
        status: str | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Fixed-rate Loan History Orders.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#get-fixed-rate-loan-history-orders
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_get_history_orders",
            self._native_params(
                **{
                    "orderId": order_id,
                    "coin": coin,
                    "status": status,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def margin_borrow_fixed_loan_repay(
        self, *, order_id: str, coin: str, amount: str
    ) -> dict[str, Any]:
        """
        Fixed-rate Loan Repay.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#fixed-rate-loan-repay
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_repay",
            self._native_params(**{"orderId": order_id, "coin": coin, "amount": amount}),
        )

    async def margin_borrow_fixed_loan_renew(
        self, *, order_id: str, coin: str, amount: str
    ) -> dict[str, Any]:
        """
        Fixed-rate Loan Renew.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#fixed-rate-loan-renew
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_renew",
            self._native_params(**{"orderId": order_id, "coin": coin, "amount": amount}),
        )

    async def margin_borrow_fixed_loan_get_max_renewable(
        self, *, order_id: str, coin: str
    ) -> dict[str, Any]:
        """
        Get Max Renewable.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#get-max-renewable
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_get_max_renewable",
            self._native_params(**{"orderId": order_id, "coin": coin}),
        )

    async def margin_borrow_fixed_loan_get_rates(
        self, *, coin: str, term: str | None = None
    ) -> dict[str, Any]:
        """
        Get Fixed-rate Loan Rates.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/account/margin-borrow#get-fixed-rate-loan-rates
        """
        return await self._native_private(
            "margin_borrow_fixed_loan_get_rates",
            self._native_params(**{"coin": coin, "term": term}),
        )

    async def classic_common_apidata_margin_iso_borrow_ratio(
        self, *, symbol: str, period: str | None = None
    ) -> dict[str, Any]:
        """
        Get Isolated margin borrowing ratio Data.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/classic-common-apidata/classic-common-apidata#get-isolated-margin-borrowing-ratio-data
        """
        return await self._native_public(
            "classic_common_apidata_margin_iso_borrow_ratio",
            self._native_params(**{"symbol": symbol, "period": period}),
        )

    async def classic_common_apidata_margin_loan_growth(
        self, *, symbol: str, period: str | None = None, coin: str | None = None
    ) -> dict[str, Any]:
        """
        Get Margin loan growth rate Data.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/classic-common-apidata/classic-common-apidata#get-margin-loan-growth-rate-data
        """
        return await self._native_public(
            "classic_common_apidata_margin_loan_growth",
            self._native_params(**{"symbol": symbol, "period": period, "coin": coin}),
        )
