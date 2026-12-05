"""Binance Fully Paid Securities Lending (FPSL) methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class FpslHTTP(AccountHTTP, MarketHTTP):
    """FPSL for equity accounts; enrolling and switching lending change account state."""

    async def get_fpsl_disclaimer(
        self,
        *,
        locale: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get FPSL Disclaimer (USER_DATA).

        GET /sapi/v1/equity/fpsl/disclaimer.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-disclaimer
        """
        return await self._native_private(
            "get_fpsl_disclaimer", self._params(locale=locale, recvWindow=recv_window)
        )

    async def enroll_fpsl(
        self,
        *,
        q1_balance_declared: bool | None = None,
        q2_income_declared: bool | None = None,
        q3_liquid_assets_declared: bool | None = None,
        q4_experience_declared: bool | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit FPSL Enroll (TRADE).

        POST /sapi/v1/equity/fpsl/enroll. Enrolling agrees to the FPSL disclaimer. Send at least one
        of the four declarations; at least one must be true to be eligible.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-enroll
        """
        return await self._native_private(
            "enroll_fpsl",
            self._params(
                q1BalanceDeclared=q1_balance_declared,
                q2IncomeDeclared=q2_income_declared,
                q3LiquidAssetsDeclared=q3_liquid_assets_declared,
                q4ExperienceDeclared=q4_experience_declared,
                recvWindow=recv_window,
            ),
        )

    async def get_fpsl_status(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get FPSL Status (USER_DATA).

        GET /sapi/v1/equity/fpsl/status.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-status
        """
        return await self._native_private("get_fpsl_status", self._params(recvWindow=recv_window))

    async def close_fpsl(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Cancel FPSL (Switch Close) (TRADE).

        POST /sapi/v1/equity/fpsl/switch/close. New lending stops at once. Opening and closing share
        one quota: at most 3 switches per day and 5 minutes between switches.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-cancel
        """
        return await self._native_private("close_fpsl", self._params(recvWindow=recv_window))

    async def reopen_fpsl(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Reopen FPSL (Switch Open) (TRADE).

        POST /sapi/v1/equity/fpsl/switch/open. Opening and closing share one quota: at most 3
        switches per day and 5 minutes between switches.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-reopen
        """
        return await self._native_private("reopen_fpsl", self._params(recvWindow=recv_window))

    async def get_fpsl_overview(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get FPSL Overview (USER_DATA).

        GET /sapi/v1/equity/fpsl/overview.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-overview
        """
        return await self._native_private("get_fpsl_overview", self._params(recvWindow=recv_window))

    async def get_fpsl_on_loan(
        self,
        *,
        start_date: str,
        end_date: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get FPSL On-Loan (USER_DATA).

        GET /sapi/v1/equity/fpsl/on-loan. startDate and endDate are YYYY-MM-DD dates in US Eastern
        time.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-on-loan
        """
        return await self._native_private(
            "get_fpsl_on_loan",
            self._params(startDate=start_date, endDate=end_date, recvWindow=recv_window),
        )

    async def get_fpsl_symbol_history(
        self,
        *,
        asset_code: str,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get FPSL Symbol History (USER_DATA).

        GET /sapi/v1/equity/fpsl/symbol/history.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-fpsl/api/rest-api/account#fpsl-symbol-history
        """
        return await self._native_private(
            "get_fpsl_symbol_history",
            self._params(assetCode=asset_code, page=page, size=size, recvWindow=recv_window),
        )
