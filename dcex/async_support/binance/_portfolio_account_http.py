"""Binance Portfolio Account (Capital Connect) methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class PortfolioAccountHTTP(AccountHTTP, MarketHTTP):
    """Portfolio Account reads for trading teams and investors, and the sharing switch."""

    async def get_portfolio_account_basic_info(
        self,
        *,
        portfolio_account_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Portfolio Basic Info for Trading Team V2.

        GET /sapi/v2/portfolio-account/trading-team/portfolio-basic-info. Omit portfolioAccountId to
        list every portfolio of the trading team.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-portfolio-basic-info-for-trading-team-v2
        """
        return await self._native_private(
            "get_portfolio_account_basic_info",
            self._params(portfolioAccountId=portfolio_account_id, recvWindow=recv_window),
        )

    async def get_portfolio_account_nav_history(
        self,
        *,
        portfolio_account_id: int,
        begin_nav_day: str | None = None,
        end_nav_day: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Portfolio NAV History for Trading Team V2.

        GET /sapi/v2/portfolio-account/trading-team/portfolio-nav-info. beginNavDay and endNavDay
        are yyyyMMdd dates.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-portfolio-nav-history-for-trading-team-v2
        """
        return await self._native_private(
            "get_portfolio_account_nav_history",
            self._params(
                portfolioAccountId=portfolio_account_id,
                beginNavDay=begin_nav_day,
                endNavDay=end_nav_day,
                recvWindow=recv_window,
            ),
        )

    async def get_portfolio_account_investor_history(
        self,
        *,
        portfolio_account_id: int,
        investor_id: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Investor Operation History for Trading Team V2.

        GET /sapi/v2/portfolio-account/trading-team/investor-portfolio-his-info.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-investor-operation-history-for-trading-team-v2
        """
        return await self._native_private(
            "get_portfolio_account_investor_history",
            self._params(
                portfolioAccountId=portfolio_account_id,
                investorId=investor_id,
                recvWindow=recv_window,
            ),
        )

    async def get_portfolio_account_redemption_calendar(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Redemption Calendar for Trading Team V2.

        GET /sapi/v2/capital-connect/trading-team/redemption/calendar.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#redemption-calendar-v2
        """
        return await self._native_private(
            "get_portfolio_account_redemption_calendar", self._params(recvWindow=recv_window)
        )

    async def set_portfolio_account_api_sharing(
        self,
        *,
        portfolio_account_id: str,
        enabled: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Change API Sharing Switch.

        POST /sapi/v2/portfolio-account/trading-team/change-api-sharing-switch. Call it with the
        Manager Parent Account (trading team) API key. The change takes effect immediately.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#change-api-sharing-switch
        """
        return await self._native_private(
            "set_portfolio_account_api_sharing",
            self._params(
                portfolioAccountId=portfolio_account_id, enabled=enabled, recvWindow=recv_window
            ),
        )

    async def get_portfolio_account_api_sharing_status(
        self,
        *,
        portfolio_account_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query API Sharing Status.

        GET /sapi/v2/portfolio-account/trading-team/api-sharing-status. Call it with the Manager
        Parent Account (trading team) API key.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-api-sharing-status
        """
        return await self._native_private(
            "get_portfolio_account_api_sharing_status",
            self._params(portfolioAccountId=portfolio_account_id, recvWindow=recv_window),
        )

    async def get_portfolio_account_investor_nav_history(
        self,
        *,
        portfolio_id: str,
        begin_nav_day: str | None = None,
        end_nav_day: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Portfolio NAV History for Investor.

        GET /sapi/v1/portfolio-account/investor/portfolio-nav-info. The caller must hold the
        portfolio. beginNavDay and endNavDay are yyyyMMdd dates.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-portfolio-nav-history-for-investor
        """
        return await self._native_private(
            "get_portfolio_account_investor_nav_history",
            self._params(
                portfolioId=portfolio_id,
                beginNavDay=begin_nav_day,
                endNavDay=end_nav_day,
                recvWindow=recv_window,
            ),
        )

    async def get_portfolio_account_investor_records(
        self,
        *,
        portfolio_id: str,
        begin_day: str | None = None,
        end_day: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Investor Portfolio History Info.

        GET /sapi/v1/portfolio-account/investor/portfolio-history-info. Call it with the investor's
        own API key. beginDay and endDay are yyyyMMdd dates; the range is at most 90 days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-investor-portfolio-history-info
        """
        return await self._native_private(
            "get_portfolio_account_investor_records",
            self._params(
                portfolioId=portfolio_id, beginDay=begin_day, endDay=end_day, recvWindow=recv_window
            ),
        )

    async def get_portfolio_account_investor_asset_value(
        self,
        *,
        portfolio_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Investor Portfolio Realtime Asset Value.

        GET /sapi/v1/portfolio-account/investor/portfolio-realtime-asset-value. Call it with the
        investor's own API key.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-portfolio-account/api/rest-api/~#query-investor-portfolio-realtime-asset-value
        """
        return await self._native_private(
            "get_portfolio_account_investor_asset_value",
            self._params(portfolioId=portfolio_id, recvWindow=recv_window),
        )
