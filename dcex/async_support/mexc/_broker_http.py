"""MEXC Broker API endpoint mixin."""

from typing import Any

from ._http_manager import HTTPManager


class BrokerHTTP(HTTPManager):
    """MEXC Broker API: sub-accounts, their API keys, deposits and rebates."""

    async def create_broker_sub_account(
        self,
        *,
        sub_account: str,
        note: str,
        password: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/broker/sub-account/virtualSubAccount.

        ``password`` is the MD5 digest as 32 hexadecimal digits, not the password itself.
        Source: https://www.mexc.com/api-docs/broker/endpoints/create-a-sub-account
        """
        return await self._native_private(
            "create_broker_sub_account",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "note": note,
                    "password": password,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_sub_accounts(
        self,
        *,
        sub_account: str | None = None,
        page: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/sub-account/list.

        Source: https://www.mexc.com/api-docs/broker/endpoints/query-sub-account-list
        """
        return await self._native_private(
            "get_broker_sub_accounts",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "page": page,
                    "limit": limit,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_sub_account_status(
        self,
        *,
        sub_account: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/sub-account/status.

        Source: https://www.mexc.com/api-docs/broker/endpoints/query-sub-account-status
        """
        return await self._native_private(
            "get_broker_sub_account_status",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def create_broker_sub_account_api_key(
        self,
        *,
        sub_account: str,
        permissions: str,
        ip: str | None = None,
        note: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/broker/sub-account/apiKey.

        Source: https://www.mexc.com/api-docs/broker/endpoints/create-an-apikey-for-a-sub-account
        """
        return await self._native_private(
            "create_broker_sub_account_api_key",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "permissions": permissions,
                    "ip": ip,
                    "note": note,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_sub_account_api_keys(
        self,
        *,
        sub_account: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/sub-account/apiKey.

        Source: https://www.mexc.com/api-docs/broker/endpoints/query-the-apikey-of-a-sub-account
        """
        return await self._native_private(
            "get_broker_sub_account_api_keys",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def delete_broker_sub_account_api_key(
        self,
        *,
        sub_account: str,
        api_key: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        DELETE /api/v3/broker/sub-account/apiKey.

        Source: https://www.mexc.com/api-docs/broker/endpoints/delete-the-apikey-of-a-sub-account
        """
        return await self._native_private(
            "delete_broker_sub_account_api_key",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "apiKey": api_key,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def create_broker_sub_account_deposit_address(
        self,
        *,
        coin: str,
        network: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/broker/capital/deposit/subAddress.

        Source: https://www.mexc.com/api-docs/broker/endpoints/generate-deposit-address-of-sub-account
        """
        return await self._native_private(
            "create_broker_sub_account_deposit_address",
            self._native_params(
                **{
                    "coin": coin,
                    "network": network,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_sub_account_deposit_address(
        self,
        *,
        coin: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/capital/deposit/subAddress.

        Source: https://www.mexc.com/api-docs/broker/endpoints/deposit-address-of-sub-account
        """
        return await self._native_private(
            "get_broker_sub_account_deposit_address",
            self._native_params(
                **{
                    "coin": coin,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_sub_account_deposit_history(
        self,
        *,
        coin: str | None = None,
        status: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        page: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/capital/deposit/subHisrec.

        Source: https://www.mexc.com/api-docs/broker/endpoints/query-sub-account-deposit-history
        """
        return await self._native_private(
            "get_broker_sub_account_deposit_history",
            self._native_params(
                **{
                    "coin": coin,
                    "status": status,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "page": page,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_all_sub_account_deposit_history(
        self,
        *,
        coin: str | None = None,
        status: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        limit: int | None = None,
        page: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/capital/deposit/subHisrec/getall.

        Source: https://www.mexc.com/api-docs/broker/endpoints/query-all-sub-account-deposit-historyrecent-3-days
        """
        return await self._native_private(
            "get_broker_all_sub_account_deposit_history",
            self._native_params(
                **{
                    "coin": coin,
                    "status": status,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "page": page,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def enable_broker_sub_account_futures(
        self,
        *,
        sub_account: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/broker/sub-account/futures.

        Source: https://www.mexc.com/api-docs/broker/endpoints/enable-futures-for-sub-account
        """
        return await self._native_private(
            "enable_broker_sub_account_futures",
            self._native_params(
                **{
                    "subAccount": sub_account,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_broker_rebate_history(
        self,
        *,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        page_size: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/broker/rebate/taxQuery.

        Source: https://www.mexc.com/api-docs/broker/endpoints/get-broker-rebate-history-records
        """
        return await self._native_private(
            "get_broker_rebate_history",
            self._native_params(
                **{
                    "startTime": start_time,
                    "endTime": end_time,
                    "page": page,
                    "pageSize": page_size,
                    "recvWindow": recv_window,
                }
            ),
        )
