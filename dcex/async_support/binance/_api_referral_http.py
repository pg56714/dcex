"""Binance OMS Toolkit (API referral) methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class ApiReferralHTTP(AccountHTTP, MarketHTTP):
    """OMS Toolkit API referral routes; the customization POSTs change account state."""

    async def set_spot_api_referral_user_customization(
        self,
        *,
        customer_id: str,
        api_agent_code: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Customize Id For Spot Client (USER_DATA).

        POST /sapi/v1/apiReferral/userCustomization. customerId must be unique.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#customize-id-for-spot-client
        """
        return await self._native_private(
            "set_spot_api_referral_user_customization",
            self._params(
                customerId=customer_id, apiAgentCode=api_agent_code, recvWindow=recv_window
            ),
        )

    async def get_spot_api_referral_user_customization(
        self,
        *,
        api_agent_code: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get User’s Customize Id (Spot) (USER_DATA).

        GET /sapi/v1/apiReferral/userCustomization.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#get-user-scustomize-id
        """
        return await self._native_private(
            "get_spot_api_referral_user_customization",
            self._params(apiAgentCode=api_agent_code, recvWindow=recv_window),
        )

    async def set_spot_api_referral_customization(
        self,
        *,
        customer_id: str,
        email: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Partner Customize Id For Client (USER_DATA).

        POST /sapi/v1/apiReferral/customization. customerId must be unique; for the same email it is
        replaced at once.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#partner-customize-id-for-client
        """
        return await self._native_private(
            "set_spot_api_referral_customization",
            self._params(customerId=customer_id, email=email, recvWindow=recv_window),
        )

    async def get_spot_api_referral_customization(
        self,
        *,
        customer_id: str | None = None,
        email: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Client Email Customized Id (USER_DATA).

        GET /sapi/v1/apiReferral/customization. Send customerId or email, not both.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#get-client-email-customized-id
        """
        return await self._native_private(
            "get_spot_api_referral_customization",
            self._params(customerId=customer_id, email=email, recvWindow=recv_window),
        )

    async def get_spot_api_referral_new_user_status(
        self,
        *,
        api_agent_code: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Client If The New User (Spot) (USER_DATA).

        GET /sapi/v1/apiReferral/ifNewUser.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#query-client-if-the-new-user
        """
        return await self._native_private(
            "get_spot_api_referral_new_user_status",
            self._params(apiAgentCode=api_agent_code, recvWindow=recv_window),
        )

    async def get_spot_api_referral_kickback_records(
        self,
        *,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Rebate Recent Record.

        GET /sapi/v1/apiReferral/kickback/recentRecord. Only the past 7 days are returned.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#query-rebate-recent-record
        """
        return await self._native_private(
            "get_spot_api_referral_kickback_records",
            self._params(
                startTime=start_time, endTime=end_time, limit=limit, recvWindow=recv_window
            ),
        )

    async def get_spot_api_referral_rebate_records(
        self,
        *,
        start_time: int,
        end_time: int,
        limit: int,
        customer_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Partner Rebate Recent Record.

        GET /sapi/v1/apiReferral/rebate/recentRecord. The startTime..endTime span must be within 7
        days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/spot#query-partner-rebate-recent-record
        """
        return await self._native_private(
            "get_spot_api_referral_rebate_records",
            self._params(
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                customerId=customer_id,
                recvWindow=recv_window,
            ),
        )

    async def set_pm_api_referral_user_customization(
        self,
        *,
        customer_id: str,
        broker_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Customize Id For PAPI Client (USER_DATA).

        POST /papi/v1/apiReferral/userCustomization. customerId must be unique.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#customize-id-for-papi-client
        """
        return await self._native_private(
            "set_pm_api_referral_user_customization",
            self._params(customerId=customer_id, brokerId=broker_id, recvWindow=recv_window),
        )

    async def get_pm_api_referral_user_customization(
        self,
        *,
        broker_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get User Customize Id (PAPI).

        GET /papi/v1/apiReferral/userCustomization.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-user-customize-id
        """
        return await self._native_private(
            "get_pm_api_referral_user_customization",
            self._params(brokerId=broker_id, recvWindow=recv_window),
        )

    async def set_futures_api_referral_user_customization(
        self,
        *,
        customer_id: str,
        broker_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Customize Id For Futures Client (USER_DATA).

        POST /fapi/v1/apiReferral/userCustomization. customerId must be unique. Portfolio Margin
        users use the PM route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#customize-id-for-futures-client
        """
        return await self._native_private(
            "set_futures_api_referral_user_customization",
            self._params(customerId=customer_id, brokerId=broker_id, recvWindow=recv_window),
        )

    async def get_futures_api_referral_user_customization(
        self,
        *,
        broker_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get User's Customize Id (Futures) (USER_DATA).

        GET /fapi/v1/apiReferral/userCustomization.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-users-customize-id
        """
        return await self._native_private(
            "get_futures_api_referral_user_customization",
            self._params(brokerId=broker_id, recvWindow=recv_window),
        )

    async def set_futures_api_referral_customization(
        self,
        *,
        customer_id: str,
        email: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Partner Customize Id For Futures Client (USER_DATA).

        POST /fapi/v1/apiReferral/customization. customerId must be unique.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#partner-customize-id-for-futures-client
        """
        return await self._native_private(
            "set_futures_api_referral_customization",
            self._params(customerId=customer_id, email=email, recvWindow=recv_window),
        )

    async def get_futures_api_referral_customization(
        self,
        *,
        customer_id: str | None = None,
        email: str | None = None,
        page: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Futures Client Email Customized Id (USER_DATA).

        GET /fapi/v1/apiReferral/customization. Send customerId or email, not both.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-futures-client-email-customized-id
        """
        return await self._native_private(
            "get_futures_api_referral_customization",
            self._params(
                customerId=customer_id, email=email, page=page, limit=limit, recvWindow=recv_window
            ),
        )

    async def get_futures_api_referral_overview(
        self,
        *,
        kind_type: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Rebate Data Overview (USER_DATA).

        GET /fapi/v1/apiReferral/overview. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-rebate-data-overview
        """
        return await self._native_private(
            "get_futures_api_referral_overview",
            self._params(type=kind_type, recvWindow=recv_window),
        )

    async def get_futures_api_referral_rebate_volume(
        self,
        *,
        kind_type: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Rebate Volume (USER_DATA).

        GET /fapi/v1/apiReferral/rebateVol. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-rebate-volume
        """
        return await self._native_private(
            "get_futures_api_referral_rebate_volume",
            self._params(
                type=kind_type,
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def get_futures_api_referral_trader_summary(
        self,
        *,
        customer_id: str | None = None,
        kind_type: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Trader Detail (USER_DATA).

        GET /fapi/v1/apiReferral/traderSummary. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-trader-detail
        """
        return await self._native_private(
            "get_futures_api_referral_trader_summary",
            self._params(
                customerId=customer_id,
                type=kind_type,
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def get_futures_api_referral_trader_number(
        self,
        *,
        kind_type: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Trader Number (USER_DATA).

        GET /fapi/v1/apiReferral/traderNum. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-trader-number
        """
        return await self._native_private(
            "get_futures_api_referral_trader_number",
            self._params(
                type=kind_type,
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def get_futures_api_referral_trade_volume(
        self,
        *,
        kind_type: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get User Trade Volume (USER_DATA).

        GET /fapi/v1/apiReferral/tradeVol. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#get-user-trade-volume
        """
        return await self._native_private(
            "get_futures_api_referral_trade_volume",
            self._params(
                type=kind_type,
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def get_pm_api_referral_new_user_status(
        self,
        *,
        broker_id: str,
        kind_type: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query PAPI Client New User Status (USER_DATA).

        GET /papi/v1/apiReferral/ifNewUser. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#query-papi-client-new-user-status
        """
        return await self._native_private(
            "get_pm_api_referral_new_user_status",
            self._params(brokerId=broker_id, type=kind_type, recvWindow=recv_window),
        )

    async def get_futures_api_referral_new_user_status(
        self,
        *,
        broker_id: str,
        kind_type: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Futures Client New User Status (USER_DATA).

        GET /fapi/v1/apiReferral/ifNewUser. type is 1 for USD-M (the default) or 2 for COIN-M
        futures; COIN-M has no other route.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-oms/api/rest-api/futures#query-futures-client-new-user-status
        """
        return await self._native_private(
            "get_futures_api_referral_new_user_status",
            self._params(brokerId=broker_id, type=kind_type, recvWindow=recv_window),
        )
