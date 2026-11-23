"""Generated bingx market HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedMarketHTTP(MarketHTTP):
    """Market API methods."""

    async def post_api_lindorm_v1_ai_kline_query(
        self,
        *,
        indicator_type: str,
        access_token: str,
        proxy_user: str,
        symbol: str | None = None,
        interval: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        offset: str | None = None,
        size: str | None = None,
    ) -> Any:  # noqa: ANN401
        """Internal Lindorm Query.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://github.com/BingX-API/api-ai-skills/blob/5fb44d121b7e10ef3493bb4de21fedf7e5c98ac6/skills/bingx-trading-plan/api-reference.md#L3
        """
        return await self._native_private(
            "post_api_lindorm_v1_ai_kline_query",
            self._native_params(
                **{
                    "indicatorType": indicator_type,
                    "access_token": access_token,
                    "proxy_user": proxy_user,
                    "symbol": symbol,
                    "interval": interval,
                    "startTime": start_time,
                    "endTime": end_time,
                    "offset": offset,
                    "size": size,
                }
            ),
        )

    async def get_swap_v1_quote_chart_symbols(
        self, *, symbol: str | None = None, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Chart Supported Symbols.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Chart%20Supported%20Symbols
        """
        return await self._native_private(
            "get_swap_v1_quote_chart_symbols",
            self._native_params(**{"symbol": symbol, "recvWindow": recv_window}),
        )

    async def get_swap_v1_open_interest_history(
        self, *, symbol: str, interval: str, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Open Interest History.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Open%20Interest%20History
        """
        return await self._native_private(
            "get_swap_v1_open_interest_history",
            self._native_params(
                **{"symbol": symbol, "interval": interval, "recvWindow": recv_window}
            ),
        )

    async def get_swap_v1_long_short_ratio_history(
        self,
        *,
        symbol: str,
        interval: str,
        ratio_type: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """Long Short Ratio History.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Long%20Short%20Ratio%20History
        """
        return await self._native_private(
            "get_swap_v1_long_short_ratio_history",
            self._native_params(
                **{
                    "symbol": symbol,
                    "interval": interval,
                    "ratioType": ratio_type,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_swap_v1_liquidation_statistics(
        self, *, symbol: str, interval: str, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Liquidation Statistics.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Liquidation%20Statistics
        """
        return await self._native_private(
            "get_swap_v1_liquidation_statistics",
            self._native_params(
                **{"symbol": symbol, "interval": interval, "recvWindow": recv_window}
            ),
        )

    async def get_swap_v1_liquidation_levels(
        self, *, symbol: str, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Liquidation Levels.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Liquidation%20Levels
        """
        return await self._native_private(
            "get_swap_v1_liquidation_levels",
            self._native_params(**{"symbol": symbol, "recvWindow": recv_window}),
        )

    async def get_swap_v1_liquidation_heatmap(
        self, *, symbol: str, interval: str, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Liquidation Heatmap.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Trading%20Statistics/Liquidation%20Heatmap
        """
        return await self._native_private(
            "get_swap_v1_liquidation_heatmap",
            self._native_params(
                **{"symbol": symbol, "interval": interval, "recvWindow": recv_window}
            ),
        )

    async def get_swap_v1_quote_trading_schedule(self, *, symbol: str | None = None) -> Any:  # noqa: ANN401
        """Trading Schedule.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://bingx-api.github.io/docs-v3/#/en/Swap/Market%20Data/Trading%20Schedule
        """
        return await self._native_public(
            "get_swap_v1_quote_trading_schedule", self._native_params(**{"symbol": symbol})
        )
