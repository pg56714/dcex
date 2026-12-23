"""Generated bitget stp HTTP methods."""

from typing import Any

from .._market_http import MarketHTTP


class GeneratedStpHTTP(MarketHTTP):
    """Stp API methods."""

    async def uta_account_create_stp_group(self, *, group_name: str) -> dict[str, Any]:
        """
        Create STP Group.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/stp-group/uta-account-stp-group#create-stp-group
        """
        return await self._native_private(
            "uta_account_create_stp_group", self._native_params(**{"groupName": group_name})
        )

    async def uta_account_get_stp_group_list(self) -> dict[str, Any]:
        """
        Get STP Group List.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/stp-group/uta-account-stp-group#get-stp-group-list
        """
        return await self._native_private(
            "uta_account_get_stp_group_list", self._native_params(**{})
        )

    async def uta_account_add_stp_group_members(
        self, *, uids: str, group_id: str
    ) -> dict[str, Any]:
        """
        Add STP Group Members.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/stp-group/uta-account-stp-group#add-stp-group-members
        """
        return await self._native_private(
            "uta_account_add_stp_group_members",
            self._native_params(**{"uids": uids, "groupId": group_id}),
        )

    async def uta_account_remove_stp_group_members(
        self, *, uids: str, group_id: str
    ) -> dict[str, Any]:
        """
        Remove STP Group Members.

        Use native exchange symbols. Optional fields retain their documented types.
        Source: https://www.bitget.com/docs/catalog/stp-group/uta-account-stp-group#remove-stp-group-members
        """
        return await self._native_private(
            "uta_account_remove_stp_group_members",
            self._native_params(**{"uids": uids, "groupId": group_id}),
        )
