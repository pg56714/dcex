"""Generated bitget custody HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedCustodyHTTP(MarketHTTP):
    """Custody API methods."""

    async def custody_get_binding_info(self, *, custody_channel: str) -> dict[str, Any]:
        """
        Get Custody Binding Info.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#get-custody-binding-info
        """
        return await self._native_private(
            "custody_get_binding_info", self._native_params(**{"custodyChannel": custody_channel})
        )

    async def custody_get_delegated_records(
        self,
        *,
        custody_channel: str,
        type_: str | None = None,
        coin: str | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Delegated Deposit/Withdrawal Records.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#get-delegated-records
        """
        return await self._native_private(
            "custody_get_delegated_records",
            self._native_params(
                **{
                    "custodyChannel": custody_channel,
                    "type": type_,
                    "coin": coin,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def custody_get_settlement_records(
        self,
        *,
        custody_channel: str,
        start_time: str | None = None,
        end_time: str | None = None,
        limit: str | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any]:
        """
        Get Settlement Records.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#get-settlement-records
        """
        return await self._native_private(
            "custody_get_settlement_records",
            self._native_params(
                **{
                    "custodyChannel": custody_channel,
                    "startTime": start_time,
                    "endTime": end_time,
                    "limit": limit,
                    "cursor": cursor,
                }
            ),
        )

    async def custody_get_assets(self, *, custody_channel: str) -> dict[str, Any]:
        """
        Get Mapped and Collateral Assets.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#get-custody-assets
        """
        return await self._native_private(
            "custody_get_assets", self._native_params(**{"custodyChannel": custody_channel})
        )

    async def custody_create_custody_sub(
        self, *, custody_channel: str, username: str, note: str | None = None
    ) -> dict[str, Any]:
        """
        Create Custody Sub-account.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#create-custody-sub-account
        """
        return await self._native_private(
            "custody_create_custody_sub",
            self._native_params(
                **{"custodyChannel": custody_channel, "username": username, "note": note}
            ),
        )

    async def custody_create_custody_sub_api(
        self,
        *,
        sub_uid: str,
        permissions: list[Any],
        permission_type: str,
        passphrase: str,
        note: str | None = None,
    ) -> dict[str, Any]:
        """
        Create Custody Sub-account API Key.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/custody/custody#create-custody-sub-account-api-key
        """
        return await self._native_private(
            "custody_create_custody_sub_api",
            self._native_params(
                **{
                    "subUid": sub_uid,
                    "permissions": permissions,
                    "permissionType": permission_type,
                    "passphrase": passphrase,
                    "note": note,
                }
            ),
        )
