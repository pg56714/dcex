"""Binance Link Plus methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class LinkPlusHTTP(AccountHTTP, MarketHTTP):
    """Link Plus sub-group and liquidity program reads."""

    async def get_link_plus_overview(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Link Plus Overview.

        GET /sapi/v1/vip/link-plus/overview.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/~#query-link-plus-overview
        """
        return await self._native_private(
            "get_link_plus_overview", self._params(recvWindow=recv_window)
        )

    async def get_link_plus_liquidity_program_overview(
        self,
        *,
        group_id: list[int] | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Overview for Sub-Groups.

        GET /sapi/v1/vip/liquidity-programs/subgroups/overview. groupId takes up to 50 sub-group
        IDs, each sent as its own groupId pair.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/~#query-liquidity-program-overview-for-sub-groups
        """
        return await self._native_private(
            "get_link_plus_liquidity_program_overview",
            self._params(groupId=group_id, recvWindow=recv_window),
        )

    async def get_link_plus_liquidity_program_performance(
        self,
        *,
        group_id: list[int] | None = None,
        date: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Performance for Sub-Groups.

        GET /sapi/v1/vip/liquidity-programs/subgroups/performance. groupId takes up to 50 sub-group
        IDs, each sent as its own groupId pair.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/~#query-liquidity-program-performance-for-sub-groups
        """
        return await self._native_private(
            "get_link_plus_liquidity_program_performance",
            self._params(groupId=group_id, date=date, recvWindow=recv_window),
        )

    async def get_link_plus_liquidity_program_weekly_result(
        self,
        *,
        group_id: list[int] | None = None,
        date: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Weekly Results for Sub-Groups.

        GET /sapi/v1/vip/liquidity-programs/subgroups/weekly-result. groupId takes up to 50
        sub-group IDs, each sent as its own groupId pair. Results update after each weekly cycle, on
        Mondays around 10:00 UTC.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/~#query-liquidity-program-weekly-results-for-sub-groups
        """
        return await self._native_private(
            "get_link_plus_liquidity_program_weekly_result",
            self._params(groupId=group_id, date=date, recvWindow=recv_window),
        )

    async def get_link_plus_sub_groups(
        self,
        *,
        group_id: list[int] | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub-Groups Details.

        GET /sapi/v1/vip/link-plus/subgroups/detail. groupId takes up to 50 sub-group IDs, each sent
        as its own groupId pair.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-link-plus/api/rest-api/~#query-sub-groups-details
        """
        return await self._native_private(
            "get_link_plus_sub_groups", self._params(groupId=group_id, recvWindow=recv_window)
        )
