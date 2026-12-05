"""Binance CAAS (Binance Link broker) methods backed by Rust."""

from typing import Any

from ._account_http import AccountHTTP
from ._market_http import MarketHTTP


class CaasHTTP(AccountHTTP, MarketHTTP):
    """CAAS broker sub-accounts, API keys, transfers, commissions and rebates."""

    async def change_broker_sub_account_api_permission(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        can_trade: bool,
        margin_trade: bool,
        futures_trade: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Change Sub Account API Permission.

        POST /sapi/v1/broker/subAccountApi/permission. The calling API key needs the "trade" option.
        Margin (futures) must be enabled on the sub-account before marginTrade (futuresTrade).

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#change-sub-account-api-permission
        """
        return await self._native_private(
            "change_broker_sub_account_api_permission",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                canTrade=can_trade,
                marginTrade=margin_trade,
                futuresTrade=futures_trade,
                recvWindow=recv_window,
            ),
        )

    async def create_broker_sub_account(
        self,
        *,
        tag: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Create a Sub Account.

        POST /sapi/v1/broker/subAccount. The calling API key needs the "trade" option. tag must be
        shorter than 32 characters.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#create-asub-account
        """
        return await self._native_private(
            "create_broker_sub_account", self._params(tag=tag, recvWindow=recv_window)
        )

    async def delete_broker_sub_account(
        self,
        *,
        sub_account_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Delete Sub Account.

        DELETE /sapi/v1/broker/subAccount. Deletion cannot be undone: transfer out all funds and
        delete the sub-account's API keys first. The master account must be whitelisted and may
        delete 20 sub-accounts a day.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#delete-sub-account
        """
        return await self._native_private(
            "delete_broker_sub_account",
            self._params(subAccountId=sub_account_id, recvWindow=recv_window),
        )

    async def get_broker_sub_accounts(
        self,
        *,
        sub_account_id: str | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account.

        GET /sapi/v1/broker/subAccount.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#query-sub-account
        """
        return await self._native_private(
            "get_broker_sub_accounts",
            self._params(subAccountId=sub_account_id, page=page, size=size, recvWindow=recv_window),
        )

    async def create_broker_sub_account_api_key(
        self,
        *,
        sub_account_id: str,
        can_trade: bool,
        public_key: str | None = None,
        margin_trade: bool | None = None,
        futures_trade: bool | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Create Api Key for Sub Account.

        POST /sapi/v1/broker/subAccountApi. The calling API key needs the "trade" option. With
        publicKey the key is asymmetric (Ed25519 or RSA) and no secretKey is returned.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#create-api-key-for-sub-account
        """
        return await self._native_private(
            "create_broker_sub_account_api_key",
            self._params(
                subAccountId=sub_account_id,
                canTrade=can_trade,
                publicKey=public_key,
                marginTrade=margin_trade,
                futuresTrade=futures_trade,
                recvWindow=recv_window,
            ),
        )

    async def delete_broker_sub_account_api_key(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Delete Sub Account Api Key.

        DELETE /sapi/v1/broker/subAccountApi. The calling API key needs the "trade" option.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#delete-sub-account-api-key
        """
        return await self._native_private(
            "delete_broker_sub_account_api_key",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_api_keys(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Api Key.

        GET /sapi/v1/broker/subAccountApi.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#query-sub-account-api-key
        """
        return await self._native_private(
            "get_broker_sub_account_api_keys",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                page=page,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def delete_broker_sub_account_api_ip_restriction(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        ip_address: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Delete IP Restriction for Sub Account API Key.

        DELETE /sapi/v1/broker/subAccountApi/ipRestriction/ipList.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#delete-ip-restriction-for-sub-account-api-key
        """
        return await self._native_private(
            "delete_broker_sub_account_api_ip_restriction",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                ipAddress=ip_address,
                recvWindow=recv_window,
            ),
        )

    async def enable_broker_sub_account_futures(
        self,
        *,
        sub_account_id: str,
        futures: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Enable Futures for Sub Account.

        POST /sapi/v1/broker/subAccount/futures. futures only accepts true for now.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#enable-futures-for-sub-account
        """
        return await self._native_private(
            "enable_broker_sub_account_futures",
            self._params(subAccountId=sub_account_id, futures=futures, recvWindow=recv_window),
        )

    async def set_broker_sub_account_margin_interest_bnb_burn(
        self,
        *,
        sub_account_id: str,
        interest_bnb_burn: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Enable Or Disable BNB Burn for Sub Account Margin Interest.

        POST /sapi/v1/broker/subAccount/bnbBurn/marginInterest. Margin must be enabled on the
        sub-account.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#enable-or-disable-bnb-burn-for-sub-account-margin-interest
        """
        return await self._native_private(
            "set_broker_sub_account_margin_interest_bnb_burn",
            self._params(
                subAccountId=sub_account_id,
                interestBNBBurn=interest_bnb_burn,
                recvWindow=recv_window,
            ),
        )

    async def set_broker_sub_account_spot_bnb_burn(
        self,
        *,
        sub_account_id: str,
        spot_bnb_burn: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Enable Or Disable BNB Burn for Sub Account SPOT and MARGIN.

        POST /sapi/v1/broker/subAccount/bnbBurn/spot.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#enable-or-disable-bnb-burn-for-sub-account-spot-and-margin
        """
        return await self._native_private(
            "set_broker_sub_account_spot_bnb_burn",
            self._params(
                subAccountId=sub_account_id, spotBNBBurn=spot_bnb_burn, recvWindow=recv_window
            ),
        )

    async def set_broker_sub_account_api_universal_transfer_permission(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        can_universal_transfer: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Enable Universal Transfer Permission for Sub Account API Key.

        POST /sapi/v1/broker/subAccountApi/permission/universalTransfer. The calling API key needs
        the "trade" option.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#enable-universal-transfer-permission-for-sub-account-api-key
        """
        return await self._native_private(
            "set_broker_sub_account_api_universal_transfer_permission",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                canUniversalTransfer=can_universal_transfer,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_bnb_burn_status(
        self,
        *,
        sub_account_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get BNB Burn Status for Sub Account.

        GET /sapi/v1/broker/subAccount/bnbBurn/status.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#get-bnb-burn-status-for-sub-account
        """
        return await self._native_private(
            "get_broker_sub_account_bnb_burn_status",
            self._params(subAccountId=sub_account_id, recvWindow=recv_window),
        )

    async def get_broker_sub_account_api_ip_restriction(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get IP Restriction for Sub Account API Key.

        GET /sapi/v1/broker/subAccountApi/ipRestriction.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#get-ip-restriction-for-sub-account-api-key
        """
        return await self._native_private(
            "get_broker_sub_account_api_ip_restriction",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_account_info(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Link Account Information (USER_DATA).

        GET /sapi/v1/broker/info.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#link-account-information
        """
        return await self._native_private(
            "get_broker_account_info", self._params(recvWindow=recv_window)
        )

    async def update_broker_sub_account_api_ip_restriction(
        self,
        *,
        sub_account_id: str,
        sub_account_api_key: str,
        status: int,
        ip_address: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Update IP Restriction for Sub-Account API Key (For Master Account) (USER_DATA).

        POST /sapi/v2/broker/subAccountApi/ipRestriction. status is 1 (unrestricted) or 2 (trusted
        IPs only); ipAddress takes comma-separated IPs.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/account#update-ip-restriction-for-sub-account-api-key
        """
        return await self._native_private(
            "update_broker_sub_account_api_ip_restriction",
            self._params(
                subAccountId=sub_account_id,
                subAccountApiKey=sub_account_api_key,
                status=status,
                ipAddress=ip_address,
                recvWindow=recv_window,
            ),
        )

    async def create_broker_futures_account_transfer(
        self,
        *,
        sub_account_id: str,
        asset: str,
        amount: str,
        kind_type: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Futures Transfer for Link Sub Account (For Master Account) (USER_DATA).

        POST /sapi/v1/broker/futures/accountTransfer. type 1 moves spot to USD-M futures, 2 back; 3
        moves spot to COIN-M futures, 4 back.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#futures-transfer-for-link-sub-account
        """
        return await self._native_private(
            "create_broker_futures_account_transfer",
            self._params(
                subAccountId=sub_account_id,
                asset=asset,
                amount=amount,
                type=kind_type,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_deposit_history(
        self,
        *,
        sub_account_id: str | None = None,
        coin: str | None = None,
        status: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        offset: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Sub Account Deposit History.

        GET /sapi/v1/broker/subAccount/depositHist. status is 0 (pending), 6 (credited, cannot
        withdraw) or 1 (success). The window must be under 7 days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#get-sub-account-deposit-history
        """
        return await self._native_private(
            "get_broker_sub_account_deposit_history",
            self._params(
                subAccountId=sub_account_id,
                coin=coin,
                status=status,
                startTime=start_time,
                endTime=end_time,
                limit=limit,
                offset=offset,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_deposit_history_v2(
        self,
        *,
        deposit_id: str,
        sub_account_id: str,
        limit: int | None = None,
        offset: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get Sub Account Deposit History V2.

        GET /sapi/v2/broker/subAccount/depositHist.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#get-sub-account-deposit-history-v2
        """
        return await self._native_private(
            "get_broker_sub_account_deposit_history_v2",
            self._params(
                depositId=deposit_id,
                subAccountId=sub_account_id,
                limit=limit,
                offset=offset,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_futures_summary(
        self,
        *,
        futures_type: int,
        sub_account_id: str | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Futures Asset Info (V3).

        GET /sapi/v3/broker/subAccount/futuresSummary. futuresType is 1 (USD-M) or 2 (COIN-M).

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-sub-account-futures-asset-info
        """
        return await self._native_private(
            "get_broker_sub_account_futures_summary",
            self._params(
                futuresType=futures_type,
                subAccountId=sub_account_id,
                page=page,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_sub_account_margin_summary(
        self,
        *,
        sub_account_id: str | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Margin Asset Info.

        GET /sapi/v1/broker/subAccount/marginSummary. Send size when subAccountId is omitted.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-sub-account-margin-asset-info
        """
        return await self._native_private(
            "get_broker_sub_account_margin_summary",
            self._params(subAccountId=sub_account_id, page=page, size=size, recvWindow=recv_window),
        )

    async def get_broker_sub_account_spot_summary(
        self,
        *,
        sub_account_id: str | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Spot Asset Info.

        GET /sapi/v1/broker/subAccount/spotSummary. Send size when subAccountId is omitted.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-sub-account-spot-asset-info
        """
        return await self._native_private(
            "get_broker_sub_account_spot_summary",
            self._params(subAccountId=sub_account_id, page=page, size=size, recvWindow=recv_window),
        )

    async def get_broker_futures_transfer_history(
        self,
        *,
        sub_account_id: str,
        futures_type: int,
        client_tran_id: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Transfer History（FUTURES）.

        GET /sapi/v1/broker/transfer/futures. futuresType is 1 (USD-M) or 2 (COIN-M). Only the past
        30 days are returned.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-sub-account-transfer-history-futures
        """
        return await self._native_private(
            "get_broker_futures_transfer_history",
            self._params(
                subAccountId=sub_account_id,
                futuresType=futures_type,
                clientTranId=client_tran_id,
                startTime=start_time,
                endTime=end_time,
                page=page,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def create_broker_futures_transfer(
        self,
        *,
        futures_type: int,
        asset: str,
        amount: str,
        from_id: str | None = None,
        to_id: str | None = None,
        client_tran_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Sub Account Transfer（FUTURES）.

        POST /sapi/v1/broker/transfer/futures. The calling API key needs the "internal transfer"
        option. Without fromId the master account sends; without toId it receives. futuresType is 1
        (USD-M) or 2 (COIN-M).

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#sub-account-transfer-futures
        """
        return await self._native_private(
            "create_broker_futures_transfer",
            self._params(
                futuresType=futures_type,
                asset=asset,
                amount=amount,
                fromId=from_id,
                toId=to_id,
                clientTranId=client_tran_id,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_transfer_history(
        self,
        *,
        from_id: str | None = None,
        to_id: str | None = None,
        client_tran_id: str | None = None,
        show_all_status: bool | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account Transfer History（SPOT）.

        GET /sapi/v1/broker/transfer. Send fromId or toId. Binance cuts a window over 100 days to
        100 days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-sub-account-transfer-history-spot
        """
        return await self._native_private(
            "get_broker_transfer_history",
            self._params(
                fromId=from_id,
                toId=to_id,
                clientTranId=client_tran_id,
                showAllStatus=show_all_status,
                startTime=start_time,
                endTime=end_time,
                page=page,
                limit=limit,
                recvWindow=recv_window,
            ),
        )

    async def create_broker_transfer(
        self,
        *,
        asset: str,
        amount: str,
        from_id: str | None = None,
        to_id: str | None = None,
        client_tran_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Sub Account Transfer（SPOT）.

        POST /sapi/v1/broker/transfer. The calling API key needs the "internal transfer" option.
        Without fromId the master account sends; without toId it receives.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#sub-account-transfer-spot
        """
        return await self._native_private(
            "create_broker_transfer",
            self._params(
                asset=asset,
                amount=amount,
                fromId=from_id,
                toId=to_id,
                clientTranId=client_tran_id,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_universal_transfer_history(
        self,
        *,
        from_id: str | None = None,
        to_id: str | None = None,
        client_tran_id: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        limit: int | None = None,
        show_all_status: bool | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Universal Transfer History.

        GET /sapi/v1/broker/universalTransfer. Send fromId or toId. Binance cuts a window over 100
        days to 100 days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#query-universal-transfer-history
        """
        return await self._native_private(
            "get_broker_universal_transfer_history",
            self._params(
                fromId=from_id,
                toId=to_id,
                clientTranId=client_tran_id,
                startTime=start_time,
                endTime=end_time,
                page=page,
                limit=limit,
                showAllStatus=show_all_status,
                recvWindow=recv_window,
            ),
        )

    async def create_broker_universal_transfer(
        self,
        *,
        from_account_type: str,
        to_account_type: str,
        asset: str,
        amount: str,
        from_id: str | None = None,
        to_id: str | None = None,
        client_tran_id: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Universal Transfer.

        POST /sapi/v1/broker/universalTransfer. The calling API key needs the "internal transfer"
        option. Without fromId the master account sends; without toId it receives. Transfers between
        futures accounts are not supported.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/asset#universal-transfer
        """
        return await self._native_private(
            "create_broker_universal_transfer",
            self._params(
                fromAccountType=from_account_type,
                toAccountType=to_account_type,
                asset=asset,
                amount=amount,
                fromId=from_id,
                toId=to_id,
                clientTranId=client_tran_id,
                recvWindow=recv_window,
            ),
        )

    async def set_broker_coin_futures_commission_adjustment(
        self,
        *,
        sub_account_id: str,
        pair: str,
        maker_adjustment: int,
        taker_adjustment: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Change Sub Account COIN-Ⓜ Futures Commission Adjustment.

        POST /sapi/v1/broker/subAccountApi/commission/coinFutures. Adjustments are integers where
        100 is 0.01%: makerAdjustment 0..100, takerAdjustment 0..500.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#change-sub-account-coin-futures-commission-adjustment
        """
        return await self._native_private(
            "set_broker_coin_futures_commission_adjustment",
            self._params(
                subAccountId=sub_account_id,
                pair=pair,
                makerAdjustment=maker_adjustment,
                takerAdjustment=taker_adjustment,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_coin_futures_commission_adjustment(
        self,
        *,
        sub_account_id: str,
        pair: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account COIN-Ⓜ Futures Commission Adjustment.

        GET /sapi/v1/broker/subAccountApi/commission/coinFutures.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#query-sub-account-coin-futures-commission-adjustment
        """
        return await self._native_private(
            "get_broker_coin_futures_commission_adjustment",
            self._params(subAccountId=sub_account_id, pair=pair, recvWindow=recv_window),
        )

    async def set_broker_sub_account_commission(
        self,
        *,
        sub_account_id: str,
        maker_commission: str,
        taker_commission: str,
        margin_maker_commission: str | None = None,
        margin_taker_commission: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Change Sub Account Commission.

        POST /sapi/v1/broker/subAccountApi/commission. Each commission is a decimal fraction from
        0.001 (0.1%) to 0.002 (0.2%). The margin commissions cannot be sent while margin is
        disabled.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#change-sub-account-commission
        """
        return await self._native_private(
            "set_broker_sub_account_commission",
            self._params(
                subAccountId=sub_account_id,
                makerCommission=maker_commission,
                takerCommission=taker_commission,
                marginMakerCommission=margin_maker_commission,
                marginTakerCommission=margin_taker_commission,
                recvWindow=recv_window,
            ),
        )

    async def set_broker_futures_commission_adjustment(
        self,
        *,
        sub_account_id: str,
        product_symbol: str,
        maker_adjustment: int,
        taker_adjustment: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Change Sub Account USDT-Ⓜ Futures Commission Adjustment.

        POST /sapi/v1/broker/subAccountApi/commission/futures. Adjustments are integers where 100 is
        0.01%: makerAdjustment 0..200, takerAdjustment 0..400.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#change-sub-account-usdt-futures-commission-adjustment
        """
        return await self._native_private(
            "set_broker_futures_commission_adjustment",
            self._params(
                subAccountId=sub_account_id,
                product_symbol=product_symbol,
                makerAdjustment=maker_adjustment,
                takerAdjustment=taker_adjustment,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_futures_commission_adjustment(
        self,
        *,
        sub_account_id: str,
        product_symbol: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Sub Account USDT-Ⓜ Futures Commission Adjustment.

        GET /sapi/v1/broker/subAccountApi/commission/futures.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#query-sub-account-usdt-futures-commission-adjustment
        """
        return await self._native_private(
            "get_broker_futures_commission_adjustment",
            self._params(
                subAccountId=sub_account_id, product_symbol=product_symbol, recvWindow=recv_window
            ),
        )

    async def get_broker_spot_rebate_records(
        self,
        *,
        sub_account_id: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Spot Commission Rebate Recent Record.

        GET /sapi/v1/broker/rebate/recentRecord. The window must be under 7 days.

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#query-spot-commission-rebate-recent-record
        """
        return await self._native_private(
            "get_broker_spot_rebate_records",
            self._params(
                subAccountId=sub_account_id,
                startTime=start_time,
                endTime=end_time,
                page=page,
                size=size,
                recvWindow=recv_window,
            ),
        )

    async def get_broker_futures_rebate_records(
        self,
        *,
        futures_type: int,
        start_time: int,
        end_time: int,
        page: int | None = None,
        size: int | None = None,
        filter_result: bool | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Query Broker Futures Commission Rebate Record.

        GET /sapi/v1/broker/rebate/futures/recentRecord. futuresType is 1 (USD-M) or 2 (COIN-M).

        Source:
        https://developers.binance.com/en/docs/catalog/vip-and-institutional-caas/api/rest-api/fee#query-broker-futures-commission-rebate-record
        """
        return await self._native_private(
            "get_broker_futures_rebate_records",
            self._params(
                futuresType=futures_type,
                startTime=start_time,
                endTime=end_time,
                page=page,
                size=size,
                filterResult=filter_result,
                recvWindow=recv_window,
            ),
        )
