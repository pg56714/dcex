"""Binance Institutional Loan risk unit methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class InstitutionalLoanHTTP(AccountHTTP, MarketHTTP):
    """Institutional Loan risk units; every POST and the DELETE change account state."""

    async def edit_loan_group_member(
        self,
        *,
        group_id: int,
        sub_email: str,
        enable_spot: bool,
        enable_margin: bool,
    ) -> Any:  # noqa: ANN401
        """
        Add Collateral Accounts (TRADE).

        POST /sapi/v1/margin/loan-group/edit-member.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#add-collateral-accounts
        """
        return await self._native_private(
            "edit_loan_group_member",
            self._params(
                groupId=group_id,
                subEmail=sub_email,
                enableSpot=enable_spot,
                enableMargin=enable_margin,
            ),
        )

    async def close_loan_group(
        self,
        *,
        group_id: int,
    ) -> Any:  # noqa: ANN401
        """
        Close Risk Unit (TRADE).

        DELETE /sapi/v1/margin/loan-group.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#close-risk-unit
        """
        return await self._native_private("close_loan_group", self._params(groupId=group_id))

    async def get_loan_group(self) -> Any:  # noqa: ANN401
        """
        Query One Risk Unit Detail (USER_DATA).

        GET /sapi/v1/margin/loan-group.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#query-one-risk-unit-detail
        """
        return await self._native_private("get_loan_group", self._params())

    async def get_closed_loan_groups(
        self,
        *,
        current: int | None = None,
        size: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Closed Risk Unit Record (USER_DATA).

        GET /sapi/v1/margin/loan-groups/closed.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#query-closed-risk-unit-record
        """
        return await self._native_private(
            "get_closed_loan_groups", self._params(current=current, size=size)
        )

    async def get_active_loan_groups(self) -> Any:  # noqa: ANN401
        """
        Query Active Risk Units (USER_DATA).

        GET /sapi/v1/margin/loan-groups/activated.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#query-active-risk-units
        """
        return await self._native_private("get_active_loan_groups", self._params())

    async def get_loan_group_ltv_details(
        self,
        *,
        group_id: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Risk Unit Details (USER_DATA).

        GET /sapi/v1/margin/loan-group/ltv-details.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/account#query-risk-unit-details
        """
        return await self._native_private(
            "get_loan_group_ltv_details", self._params(groupId=group_id)
        )

    async def borrow_loan_group(
        self,
        *,
        group_id: int,
        asset_name: str,
        amount: str,
    ) -> Any:  # noqa: ANN401
        """
        Risk Unit Borrow (TRADE).

        POST /sapi/v1/margin/loan-group/borrow.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#risk-unit-borrow
        """
        return await self._native_private(
            "borrow_loan_group", self._params(groupId=group_id, assetName=asset_name, amount=amount)
        )

    async def get_loan_group_borrow_repay_records(
        self,
        *,
        kind_type: str,
        group_id: int | None = None,
        asset: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Risk Unit Borrow/Repay Records (USER_DATA).

        GET /sapi/v1/margin/loan-group/borrow-repay.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#risk-unit-borrow-repay-records
        """
        return await self._native_private(
            "get_loan_group_borrow_repay_records",
            self._params(
                type=kind_type,
                groupId=group_id,
                asset=asset,
                startTime=start_time,
                endTime=end_time,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_loan_group_interest_history(
        self,
        *,
        group_id: int | None = None,
        asset: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Risk Unit Interest History (USER_DATA).

        GET /sapi/v1/margin/loan-group/interest-history.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#risk-unit-interest-history
        """
        return await self._native_private(
            "get_loan_group_interest_history",
            self._params(
                groupId=group_id,
                asset=asset,
                startTime=start_time,
                endTime=end_time,
                current=current,
                size=size,
            ),
        )

    async def repay_loan_group(
        self,
        *,
        group_id: int,
        asset_name: str,
        amount: str,
        repay_from: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Risk Unit Repay (TRADE).

        POST /sapi/v1/margin/loan-group/repay. repayFrom is MARGIN (the default) or SPOT.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#risk-unit-repay
        """
        return await self._native_private(
            "repay_loan_group",
            self._params(
                groupId=group_id, assetName=asset_name, amount=amount, repayFrom=repay_from
            ),
        )

    async def get_loan_group_interest_rebate_balance(self) -> Any:  # noqa: ANN401
        """
        Query Interest Rebate Balance (USER_DATA).

        GET /sapi/v1/margin/loan-group/interest-rebate-balance.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#query-interest-rebate-balance
        """
        return await self._native_private("get_loan_group_interest_rebate_balance", self._params())

    async def get_loan_group_interest_rebate_records(
        self,
        *,
        kind_type: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Interest Rebate Balance Records (USER_DATA).

        GET /sapi/v1/margin/loan-group/interest-rebate-balance/records. type is 0 (ADD), 1 (DEDUCT)
        or 2 (INTEREST_OFFSET).

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#query-interest-rebate-balance-records
        """
        return await self._native_private(
            "get_loan_group_interest_rebate_records",
            self._params(
                type=kind_type, startTime=start_time, endTime=end_time, current=current, size=size
            ),
        )

    async def get_loan_group_max_borrowable(
        self,
        *,
        asset_name: str,
        group_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Loan Group Max Borrowable (USER_DATA).

        GET /sapi/v1/margin/loan-group/max-borrowable. groupId is required when the parent account's
        API key calls this route.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/borrow-repay#query-loan-group-max-borrowable
        """
        return await self._native_private(
            "get_loan_group_max_borrowable",
            self._params(assetName=asset_name, groupId=group_id, recvWindow=recv_window),
        )

    async def get_loan_group_force_liquidation_records(
        self,
        *,
        group_id: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Risk Unit Force Liquidation Record (USER_DATA).

        GET /sapi/v1/margin/loan-group/force-liquidation.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/trade#get-risk-unit-force-liquidation-record
        """
        return await self._native_private(
            "get_loan_group_force_liquidation_records",
            self._params(
                groupId=group_id,
                startTime=start_time,
                endTime=end_time,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_loan_group_liquidation_transfer_records(
        self,
        *,
        start_time: int | None = None,
        end_time: int | None = None,
        current: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Risk Unit Liquidation Transfer Records (USER_DATA).

        GET /sapi/v1/margin/loan-group/liquidation-transfer-record.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/transfer#query-risk-unit-liquidation-transfer-records
        """
        return await self._native_private(
            "get_loan_group_liquidation_transfer_records",
            self._params(
                startTime=start_time,
                endTime=end_time,
                current=current,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def transfer_out_loan_group(
        self,
        *,
        asset: str,
        amount: str,
        sub_email: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Risk Unit Transfer (TRADE).

        POST /sapi/v1/margin/loan-group/transfer-out. subEmail is required when the parent account's
        API key calls this route.

        Source:
        https://developers.binance.com/en/docs/catalog/advanced-trading-institutional-loan/api/rest-api/transfer#risk-unit-transfer
        """
        return await self._native_private(
            "transfer_out_loan_group",
            self._params(asset=asset, amount=amount, subEmail=sub_email, recvWindow=recv_window),
        )
