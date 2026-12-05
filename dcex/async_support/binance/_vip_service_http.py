"""Binance VIP Service methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class VipServiceHTTP(AccountHTTP, MarketHTTP):
    """VIP Service portal reads, and the futures IP whitelists, which change state."""

    async def add_vip_futures_ip_whitelists(
        self,
        *,
        endpoint: str,
        ip_addresses: list[str],
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Add Futures IP Whitelists.

        POST /sapi/v1/vip/vip-portal/futures/ip-whitelists. Adds addresses to the FAPI-MM or
        FSTREAM-MM whitelist.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#add-futures-ip-whitelists
        """
        return await self._native_private(
            "add_vip_futures_ip_whitelists",
            self._params(endpoint=endpoint, ipAddresses=ip_addresses, recvWindow=recv_window),
        )

    async def get_vip_futures_ip_whitelists(
        self,
        *,
        endpoint: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures IP Whitelists.

        GET /sapi/v1/vip/vip-portal/futures/ip-whitelists. A connection count of -1 means the IP is
        being added, -2 that its update failed.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-futures-ip-whitelists
        """
        return await self._native_private(
            "get_vip_futures_ip_whitelists", self._params(endpoint=endpoint, recvWindow=recv_window)
        )

    async def remove_vip_futures_ip_whitelists(
        self,
        *,
        endpoint: str,
        ip_addresses: list[str],
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Remove Futures IP Whitelists.

        DELETE /sapi/v1/vip/vip-portal/futures/ip-whitelists.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#remove-futures-ip-whitelists
        """
        return await self._native_private(
            "remove_vip_futures_ip_whitelists",
            self._params(endpoint=endpoint, ipAddresses=ip_addresses, recvWindow=recv_window),
        )

    async def get_compliance_notice_detail(
        self,
        *,
        kind_type: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Compliance Notice Detail.

        GET /sapi/v1/compliance/notice/detail. type is offboard, rfi or wom, in any letter case.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-compliance-notice-detail
        """
        return await self._native_private(
            "get_compliance_notice_detail", self._params(type=kind_type, recvWindow=recv_window)
        )

    async def get_vip_futures_ip_rate_limits(
        self,
        *,
        product_type: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures IP Rate Limits.

        GET /sapi/v1/vip/vip-portal/futures/rate-limits/ips.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-futures-ip-rate-limits
        """
        return await self._native_private(
            "get_vip_futures_ip_rate_limits",
            self._params(productType=product_type, recvWindow=recv_window),
        )

    async def get_vip_futures_ip_rate_limits_page(
        self,
        *,
        product_type: str,
        page_index: int,
        page_size: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures IP Rate Limits With Pagination.

        GET /sapi/v1/vip/vip-portal/futures/rate-limits/ips/pages.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-futures-ip-rate-limits-with-pagination
        """
        return await self._native_private(
            "get_vip_futures_ip_rate_limits_page",
            self._params(
                productType=product_type,
                pageIndex=page_index,
                pageSize=page_size,
                recvWindow=recv_window,
            ),
        )

    async def get_vip_futures_order_rate_limits(
        self,
        *,
        product_type: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures USER ORDER Rate Limits.

        GET /sapi/v1/vip/vip-portal/futures/rate-limits/orders.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-futures-userorder-rate-limits
        """
        return await self._native_private(
            "get_vip_futures_order_rate_limits",
            self._params(productType=product_type, recvWindow=recv_window),
        )

    async def get_vip_futures_order_rate_limits_page(
        self,
        *,
        product_type: str,
        page_index: int,
        page_size: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures USER ORDER Rate Limits With Pagination.

        GET /sapi/v1/vip/vip-portal/futures/rate-limits/orders/pages.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-futures-userorder-rate-limits-with-pagination
        """
        return await self._native_private(
            "get_vip_futures_order_rate_limits_page",
            self._params(
                productType=product_type,
                pageIndex=page_index,
                pageSize=page_size,
                recvWindow=recv_window,
            ),
        )

    async def get_vip_liquidity_program_overview(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Overview.

        GET /sapi/v1/vip/liquidity-programs/overview.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-liquidity-program-overview
        """
        return await self._native_private(
            "get_vip_liquidity_program_overview", self._params(recvWindow=recv_window)
        )

    async def get_vip_liquidity_program_performance(
        self,
        *,
        dt: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Performance.

        GET /sapi/v1/vip/liquidity-programs/performance.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-liquidity-program-performance
        """
        return await self._native_private(
            "get_vip_liquidity_program_performance", self._params(dt=dt, recvWindow=recv_window)
        )

    async def get_vip_liquidity_program_weekly_result(
        self,
        *,
        dt: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Liquidity Program Weekly Results.

        GET /sapi/v1/vip/liquidity-programs/weekly-result.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-liquidity-program-weekly-results
        """
        return await self._native_private(
            "get_vip_liquidity_program_weekly_result", self._params(dt=dt, recvWindow=recv_window)
        )

    async def get_vip_symbol_commission_fee(
        self,
        *,
        product_symbol: str,
        user_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Symbol Commission Fee.

        GET /sapi/v1/commission/queryCommissionFee. The master account queries a sub-account's fee
        on one spot symbol.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-service/api/rest-api/~#query-symbol-commission-fee
        """
        return await self._native_private(
            "get_vip_symbol_commission_fee",
            self._params(product_symbol=product_symbol, userId=user_id, recvWindow=recv_window),
        )
