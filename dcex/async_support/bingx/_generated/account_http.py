"""Generated bingx account HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedAccountHTTP(MarketHTTP):
    """Account API methods."""

    async def get_swap_v1_user_position_share_templates(
        self, *, profit_status: str | None = None, recv_window: int | None = None
    ) -> Any:  # noqa: ANN401
        """Query Position Share Templates.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://developers.bingx.com/api-docs/en?view=docs&id=swap-v1-user-positionShareTemplates
        """
        return await self._native_private(
            "get_swap_v1_user_position_share_templates",
            self._native_params(**{"profitStatus": profit_status, "recvWindow": recv_window}),
        )

    async def get_swap_v1_user_position_share_data(
        self,
        *,
        symbol: str,
        position_id: int,
        template_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """Query Position Share Data.

        Use native BingX symbols. Decimal fields are strings to preserve precision.
        Source: https://developers.bingx.com/api-docs/en?view=docs&id=swap-v1-user-positionShareData
        """
        return await self._native_private(
            "get_swap_v1_user_position_share_data",
            self._native_params(
                **{
                    "symbol": symbol,
                    "positionId": position_id,
                    "templateId": template_id,
                    "recvWindow": recv_window,
                }
            ),
        )
