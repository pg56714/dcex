"""Binance VIP CAAS commission markup methods backed by Rust."""

from json import dumps
from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class VipCaasHTTP(AccountHTTP, MarketHTTP):
    """VIP CAAS commission markup; the fee group writes change account state."""

    async def create_vip_caas_fee_group(
        self,
        *,
        group_name: str,
        maker_markup: str,
        taker_markup: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Create Fee Group (TRADE).

        POST /sapi/v1/vip/caas/commission/fee-groups. Rates are decimals: 0.002 is 0.2%. Keep the
        returned groupCode.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#create-fee-group
        """
        return await self._native_private(
            "create_vip_caas_fee_group",
            self._params(
                groupName=group_name,
                makerMarkup=maker_markup,
                takerMarkup=taker_markup,
                recvWindow=recv_window,
            ),
        )

    async def get_vip_caas_fee_groups(
        self,
        *,
        page_index: int,
        page_size: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Fee Groups (USER_DATA).

        GET /sapi/v1/vip/caas/commission/fee-groups.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#query-fee-groups
        """
        return await self._native_private(
            "get_vip_caas_fee_groups",
            self._params(pageIndex=page_index, pageSize=page_size, recvWindow=recv_window),
        )

    async def delete_vip_caas_fee_group(
        self,
        *,
        group_code: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Delete Fee Group (TRADE).

        DELETE /sapi/v1/vip/caas/commission/fee-groups. Every sub-account must be unassigned first.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#delete-fee-group
        """
        return await self._native_private(
            "delete_vip_caas_fee_group", self._params(groupCode=group_code, recvWindow=recv_window)
        )

    async def update_vip_caas_fee_group_commission(
        self,
        *,
        group_code: str,
        maker_markup: str,
        taker_markup: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Update Fee Group Commission (TRADE).

        PUT /sapi/v1/vip/caas/commission/fee-groups/commission. Both rates are required. groupCode,
        timestamp and recvWindow go in the signed query string and the rest in a JSON body that the
        signature does not cover, as the Markup integration guide requires.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#update-fee-group-commission
        """
        return await self._native_private(
            "update_vip_caas_fee_group_commission",
            self._params(
                groupCode=group_code,
                makerMarkup=maker_markup,
                takerMarkup=taker_markup,
                recvWindow=recv_window,
            ),
        )

    async def assign_vip_caas_fee_group_members(
        self,
        *,
        group_code: str,
        sub_user_ids: list[int],
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Assign Members to Fee Group (TRADE).

        POST /sapi/v1/vip/caas/commission/fee-groups/members. subUserIds takes up to 10 spot UIDs
        (not CAAS sub-account IDs), sent as a JSON array; read failedList, since a 200 can be a
        partial success. groupCode, timestamp and recvWindow go in the signed query string and the
        rest in a JSON body that the signature does not cover, as the Markup integration guide
        requires.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#assign-members-to-fee-group
        """
        return await self._native_private(
            "assign_vip_caas_fee_group_members",
            self._params(
                groupCode=group_code,
                subUserIds=dumps(sub_user_ids, separators=(",", ":")),
                recvWindow=recv_window,
            ),
        )

    async def unassign_vip_caas_fee_group_members(
        self,
        *,
        group_code: str,
        sub_user_ids: list[int],
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Unassign Members from Fee Group (TRADE).

        DELETE /sapi/v1/vip/caas/commission/fee-groups/members. subUserIds takes up to 10 spot UIDs
        (not CAAS sub-account IDs), sent as a JSON array; read failedList, since a 200 can be a
        partial success. groupCode, timestamp and recvWindow go in the signed query string and the
        rest in a JSON body that the signature does not cover, as the Markup integration guide
        requires.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#unassign-members-from-fee-group
        """
        return await self._native_private(
            "unassign_vip_caas_fee_group_members",
            self._params(
                groupCode=group_code,
                subUserIds=dumps(sub_user_ids, separators=(",", ":")),
                recvWindow=recv_window,
            ),
        )

    async def get_vip_caas_fee_group_members(
        self,
        *,
        group_code: str,
        page_index: int,
        page_size: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Fee Group Members (USER_DATA).

        GET /sapi/v1/vip/caas/commission/fee-groups/members.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#query-fee-group-members
        """
        return await self._native_private(
            "get_vip_caas_fee_group_members",
            self._params(
                groupCode=group_code,
                pageIndex=page_index,
                pageSize=page_size,
                recvWindow=recv_window,
            ),
        )

    async def get_vip_caas_member_fee_group(
        self,
        *,
        sub_user_id: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query One Member's Fee Group (USER_DATA).

        GET /sapi/v1/vip/caas/commission/member-fee-group. subUserId is the sub-account's spot UID.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/fee-groups#query-one-members-fee-group
        """
        return await self._native_private(
            "get_vip_caas_member_fee_group",
            self._params(subUserId=sub_user_id, recvWindow=recv_window),
        )

    async def get_vip_caas_markup_trade_aggregations(
        self,
        *,
        start_time: int,
        end_time: int,
        page_index: int,
        page_size: int,
        group_code: str | None = None,
        sub_user_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Markup Trade Commission Aggregation Reportings (USER_DATA).

        GET /sapi/v1/vip/caas/commission/markup-trade-aggregations. Reporting is T-1: data runs up
        to the previous day.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/reportings#query-markup-trade-commission-aggregation-reportings
        """
        return await self._native_private(
            "get_vip_caas_markup_trade_aggregations",
            self._params(
                startTime=start_time,
                endTime=end_time,
                pageIndex=page_index,
                pageSize=page_size,
                groupCode=group_code,
                subUserId=sub_user_id,
                recvWindow=recv_window,
            ),
        )

    async def get_vip_caas_markup_trade_details(
        self,
        *,
        start_time: int,
        end_time: int,
        page_index: int,
        page_size: int,
        sub_user_id: int | None = None,
        group_code: str | None = None,
        product_symbol: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Markup Trade Detail Reportings (USER_DATA).

        GET /sapi/v1/vip/caas/commission/markup-trade-details. Reporting is T-1: data runs up to the
        previous day.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-vip-caas/api/rest-api/reportings#query-markup-trade-detail-reportings
        """
        return await self._native_private(
            "get_vip_caas_markup_trade_details",
            self._params(
                startTime=start_time,
                endTime=end_time,
                pageIndex=page_index,
                pageSize=page_size,
                subUserId=sub_user_id,
                groupCode=group_code,
                product_symbol=product_symbol,
                recvWindow=recv_window,
            ),
        )
