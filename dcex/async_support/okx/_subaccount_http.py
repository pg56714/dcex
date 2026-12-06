from typing import Any

from ._http_manager import HTTPManager
from ._transfers_http import SubaccountHTTPTransfersHTTP


class SubaccountHTTP(SubaccountHTTPTransfersHTTP, HTTPManager):
    """Asynchronous OKX sub-account monitoring and transfer operations."""

    async def get_subaccount_list(
        self,
        *,
        enable: bool | str | None = None,
        subAcct: str | None = None,
        after: str | None = None,
        before: str | None = None,
        limit: int | None = None,
    ) -> dict[str, Any]:
        return await self._native_private(
            "get_subaccount_list",
            self._native_params(
                enable=enable,
                subAcct=subAcct,
                after=after,
                before=before,
                limit=limit,
            ),
        )

    async def get_subaccount_trading_balance(self, subAcct: str) -> dict[str, Any]:
        return await self._native_private(
            "get_subaccount_trading_balance", self._native_params(subAcct=subAcct)
        )

    async def get_subaccount_funding_balance(
        self, subAcct: str, ccy: list[str] | None = None
    ) -> dict[str, Any]:
        return await self._native_private(
            "get_subaccount_funding_balance",
            self._native_params(subAcct=subAcct, ccy=ccy),
        )

    async def get_subaccount_bills(
        self,
        subAcct: str | None = None,
        *,
        ccy: str | None = None,
        type: str | None = None,
        after: str | None = None,
        before: str | None = None,
        limit: int | None = None,
    ) -> dict[str, Any]:
        return await self._native_private(
            "get_subaccount_bills",
            self._native_params(
                subAcct=subAcct,
                ccy=ccy,
                type=type,
                after=after,
                before=before,
                limit=limit,
            ),
        )

    async def get_entrusted_subaccount_list(self, subAcct: str | None = None) -> dict[str, Any]:
        return await self._native_private(
            "get_entrusted_subaccount_list", self._native_params(subAcct=subAcct)
        )
