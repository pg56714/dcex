"""Generated bitget margin HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedMarginHTTP(MarketHTTP):
    """Margin API methods."""

    async def classic_common_apidata_margin_ls_ratio(
        self, *, symbol: str, period: str | None = None, coin: str | None = None
    ) -> dict[str, Any]:
        """
        Get Leveraged long-short ratio Data.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/classic-common-apidata/classic-common-apidata#get-leveraged-long-short-ratio-data
        """
        return await self._native_public(
            "classic_common_apidata_margin_ls_ratio",
            self._native_params(**{"symbol": symbol, "period": period, "coin": coin}),
        )

    async def trading_risk_rules_get_margin_loans_all(
        self, *, coin: str | None = None, level: str | None = None
    ) -> dict[str, Any]:
        """
        Get All Margin Loans.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/market/trading-risk-rules#get-all-margin-loans
        """
        return await self._native_public(
            "trading_risk_rules_get_margin_loans_all",
            self._native_params(**{"coin": coin, "level": level}),
        )

    async def trading_risk_rules_get_interest_rate_history(
        self,
        *,
        coin: str,
        start_time: str | None = None,
        end_time: str | None = None,
        level: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Interest Rate History.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/market/trading-risk-rules#get-interest-rate-history
        """
        return await self._native_private(
            "trading_risk_rules_get_interest_rate_history",
            self._native_params(
                **{
                    "coin": coin,
                    "startTime": start_time,
                    "endTime": end_time,
                    "level": level,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )
