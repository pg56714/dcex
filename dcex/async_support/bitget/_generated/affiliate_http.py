"""Generated bitget affiliate HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedAffiliateHTTP(MarketHTTP):
    """Affiliate API methods."""

    async def affiliate_get_customer_list(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        page_no: str | None = None,
        page_size: str | None = None,
        uid: str | None = None,
        referral_code: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer List.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-list
        """
        return await self._native_private(
            "affiliate_get_customer_list",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "pageNo": page_no,
                    "pageSize": page_size,
                    "uid": uid,
                    "referralCode": referral_code,
                }
            ),
        )

    async def affiliate_get_customer_asset(
        self,
        *,
        page_no: str | None = None,
        page_size: str | None = None,
        uid: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer Asset.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-asset
        """
        return await self._native_private(
            "affiliate_get_customer_asset",
            self._native_params(
                **{"pageNo": page_no, "pageSize": page_size, "uid": uid, "showSub": show_sub}
            ),
        )

    async def affiliate_get_customer_trade_volume(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        page_no: str | None = None,
        page_size: str | None = None,
        uid: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer Trade Volume.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-trade-volume
        """
        return await self._native_private(
            "affiliate_get_customer_trade_volume",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "pageNo": page_no,
                    "pageSize": page_size,
                    "uid": uid,
                    "showSub": show_sub,
                }
            ),
        )

    async def affiliate_get_customer_deposit(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        page_no: str | None = None,
        page_size: str | None = None,
        uid: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer Deposit.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-deposit
        """
        return await self._native_private(
            "affiliate_get_customer_deposit",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "pageNo": page_no,
                    "pageSize": page_size,
                    "uid": uid,
                    "showSub": show_sub,
                }
            ),
        )

    async def affiliate_get_customer_kyc_result(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        cursor: str | None = None,
        limit: str | None = None,
        uid: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer Kyc Result.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-kyc-result
        """
        return await self._native_private(
            "affiliate_get_customer_kyc_result",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "cursor": cursor,
                    "limit": limit,
                    "uid": uid,
                    "showSub": show_sub,
                }
            ),
        )

    async def affiliate_get_customer_commission(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        cursor: str | None = None,
        limit: str | None = None,
        uid: str | None = None,
        coin: str | None = None,
        symbol: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Customer Commission.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-customer-commission
        """
        return await self._native_private(
            "affiliate_get_customer_commission",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "cursor": cursor,
                    "limit": limit,
                    "uid": uid,
                    "coin": coin,
                    "symbol": symbol,
                    "showSub": show_sub,
                }
            ),
        )

    async def affiliate_get_sub_customer_list(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        cursor: str | None = None,
        limit: str | None = None,
        uid: str | None = None,
        show_sub: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Agent Sub Customer List.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-agent-sub-customer-list
        """
        return await self._native_private(
            "affiliate_get_sub_customer_list",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "cursor": cursor,
                    "limit": limit,
                    "uid": uid,
                    "showSub": show_sub,
                }
            ),
        )

    async def affiliate_get_sub_affiliate_info(
        self,
        *,
        uid: str | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        id_less_than: str | None = None,
        limit: str | None = None,
        include_down_line: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Sub Affiliate Info.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-sub-affiliate-info
        """
        return await self._native_private(
            "affiliate_get_sub_affiliate_info",
            self._native_params(
                **{
                    "uid": uid,
                    "startTime": start_time,
                    "endTime": end_time,
                    "idLessThan": id_less_than,
                    "limit": limit,
                    "includeDownLine": include_down_line,
                }
            ),
        )

    async def affiliate_get_sub_affiliate_commission(
        self,
        *,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Sub Affiliate Commission.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/affiliate/affiliate#get-sub-affiliate-commission
        """
        return await self._native_private(
            "affiliate_get_sub_affiliate_commission",
            self._native_params(
                **{"startTime": start_time, "endTime": end_time, "limit": limit, "cursor": cursor}
            ),
        )
