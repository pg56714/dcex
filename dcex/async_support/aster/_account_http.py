"""Aster V3 private account async HTTP client."""

from typing import Any

from ._http_manager import HTTPManager
from ._transfers_http import AccountHTTPTransfersHTTP


class AccountHTTP(AccountHTTPTransfersHTTP, HTTPManager):
    """HTTP client for Aster V3 private account operations."""

    async def get_spot_account(self) -> dict[str, Any] | list[Any]:
        """Retrieve Aster spot account information."""
        return await self._native_private("get_spot_account", [])

    async def get_spot_transaction_history(
        self,
        asset: str | None = None,
        type_: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster spot account transaction history."""
        return await self._native_private(
            "get_spot_transaction_history",
            self._native_params(
                asset=asset,
                type_=type_,
                startTime=startTime,
                endTime=endTime,
                limit=limit,
            ),
        )

    async def get_futures_position_mode(self) -> dict[str, Any] | list[Any]:
        """Retrieve the current Aster futures position mode."""
        return await self._native_private("get_futures_position_mode", [])

    async def set_futures_position_mode(
        self,
        dualSidePosition: bool,
    ) -> dict[str, Any] | list[Any]:
        """Change the Aster futures position mode."""
        return await self._native_private(
            "set_futures_position_mode",
            self._native_params(dualSidePosition=dualSidePosition),
        )

    async def get_futures_stp_mode(self) -> dict[str, Any] | list[Any]:
        """Retrieve the current Aster futures self-trade prevention mode."""
        return await self._native_private("get_futures_stp_mode", [])

    async def set_futures_stp_mode(self, stpMode: str) -> dict[str, Any] | list[Any]:
        """Change the Aster futures self-trade prevention mode."""
        return await self._native_private(
            "set_futures_stp_mode",
            self._native_params(stpMode=stpMode),
        )

    async def get_futures_multi_assets_mode(self) -> dict[str, Any] | list[Any]:
        """Retrieve the current Aster futures multi-assets mode."""
        return await self._native_private("get_futures_multi_assets_mode", [])

    async def set_futures_multi_assets_mode(
        self,
        multiAssetsMargin: bool,
    ) -> dict[str, Any] | list[Any]:
        """Change the Aster futures multi-assets mode."""
        return await self._native_private(
            "set_futures_multi_assets_mode",
            self._native_params(multiAssetsMargin=multiAssetsMargin),
        )

    async def get_futures_balance(self) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures account balances."""
        return await self._native_private("get_futures_balance", [])

    async def get_futures_account(self) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures account information."""
        return await self._native_private("get_futures_account", [])

    async def modify_futures_position_margin(
        self,
        product_symbol: str,
        amount: str,
        type_: int,
        positionSide: str | None = None,
        clientTranId: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Add or reduce isolated margin on an Aster futures position."""
        return await self._native_private(
            "modify_futures_position_margin",
            self._native_params(
                product_symbol=product_symbol,
                positionSide=positionSide,
                amount=amount,
                type_=type_,
                clientTranId=clientTranId,
            ),
        )

    async def get_futures_position_margin_history(
        self,
        product_symbol: str,
        type_: int | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster isolated position-margin history."""
        return await self._native_private(
            "get_futures_position_margin_history",
            self._native_params(
                product_symbol=product_symbol,
                type_=type_,
                startTime=startTime,
                endTime=endTime,
                limit=limit,
            ),
        )

    async def get_futures_position_risk(
        self,
        product_symbol: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures position information."""
        return await self._native_private(
            "get_futures_position_risk",
            self._native_params(product_symbol=product_symbol),
        )

    async def get_futures_user_trades(
        self,
        product_symbol: str,
        startTime: int | None = None,
        endTime: int | None = None,
        fromId: int | None = None,
        limit: int | None = None,
        orderId: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures account trades."""
        return await self._native_private(
            "get_futures_user_trades",
            self._native_params(
                product_symbol=product_symbol,
                startTime=startTime,
                endTime=endTime,
                fromId=fromId,
                limit=limit,
                orderId=orderId,
            ),
        )

    async def get_futures_income(
        self,
        product_symbol: str | None = None,
        incomeType: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures income history."""
        return await self._native_private(
            "get_futures_income",
            self._native_params(
                product_symbol=product_symbol,
                incomeType=incomeType,
                startTime=startTime,
                endTime=endTime,
                limit=limit,
            ),
        )

    async def get_futures_income_page(
        self,
        product_symbol: str | None = None,
        incomeType: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
        page: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve Aster futures income history page by page.

        GET /fapi/v3/incomePage returns total, page, limit, hasMore and rows shaped like
        get_futures_income. page starts at 1; limit defaults to 100 (max 1000) and
        page x limit is at most 100,000. Pass a fixed endTime while paging.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-finance-futures-api-v3.md#get-income-history-with-pagination-user_data
        """
        return await self._native_private(
            "get_futures_income_page",
            self._native_params(
                product_symbol=product_symbol,
                incomeType=incomeType,
                startTime=startTime,
                endTime=endTime,
                page=page,
                limit=limit,
            ),
        )

    async def get_referral_invitee_info(self, *, address: str) -> dict[str, Any] | list[Any]:
        """
        Check whether a wallet address joined through this account's referral.

        GET /fapi/v3/referral/inviteeInfo takes an EVM (0x + 40 hex) or Solana address and,
        for an invitee, returns the cumulative fee it paid and the rewards earned from it.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-finance-futures-api-v3.md#get-invitee-info-user_data
        """
        return await self._native_private(
            "get_referral_invitee_info", self._native_params(address=address)
        )

    async def get_futures_leverage_bracket(
        self,
        product_symbol: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures notional and leverage brackets."""
        return await self._native_private(
            "get_futures_leverage_bracket",
            self._native_params(product_symbol=product_symbol),
        )

    async def get_futures_adl_quantile(
        self,
        product_symbol: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures ADL quantile estimates."""
        return await self._native_private(
            "get_futures_adl_quantile",
            self._native_params(product_symbol=product_symbol),
        )

    async def get_futures_force_orders(
        self,
        product_symbol: str | None = None,
        autoCloseType: str | None = None,
        startTime: int | None = None,
        endTime: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures liquidation orders for the account."""
        return await self._native_private(
            "get_futures_force_orders",
            self._native_params(
                product_symbol=product_symbol,
                autoCloseType=autoCloseType,
                startTime=startTime,
                endTime=endTime,
                limit=limit,
            ),
        )

    async def get_futures_commission_rate(
        self,
        product_symbol: str,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures commission rates for the account."""
        return await self._native_private(
            "get_futures_commission_rate",
            self._native_params(product_symbol=product_symbol),
        )

    async def update_futures_mmp(
        self,
        product_symbol: str,
        windowTimeInMilliseconds: int,
        frozenTimeInMilliseconds: int,
        qtyLimit: int | None = None,
        valueLimit: int | None = None,
        deltaLimit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Configure Aster futures market-maker protection."""
        return await self._native_private(
            "update_futures_mmp",
            self._native_params(
                product_symbol=product_symbol,
                windowTimeInMilliseconds=windowTimeInMilliseconds,
                frozenTimeInMilliseconds=frozenTimeInMilliseconds,
                qtyLimit=qtyLimit,
                valueLimit=valueLimit,
                deltaLimit=deltaLimit,
            ),
        )

    async def get_futures_mmp(
        self,
        product_symbol: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Aster futures market-maker protection settings."""
        return await self._native_private(
            "get_futures_mmp",
            self._native_params(product_symbol=product_symbol),
        )

    async def delete_futures_mmp(
        self,
        product_symbol: str,
    ) -> dict[str, Any] | list[Any]:
        """Delete Aster futures market-maker protection settings."""
        return await self._native_private(
            "delete_futures_mmp",
            self._native_params(product_symbol=product_symbol),
        )

    async def reset_futures_mmp(
        self,
        product_symbol: str,
    ) -> dict[str, Any] | list[Any]:
        """Reset an Aster futures market-maker protection freeze."""
        return await self._native_private(
            "reset_futures_mmp",
            self._native_params(product_symbol=product_symbol),
        )

    async def create_spot_listen_key(self) -> dict[str, Any] | list[Any]:
        """Create an Aster spot user-data listen key."""
        return await self._native_private("create_spot_listen_key", [])

    async def keep_alive_spot_listen_key(
        self,
        listenKey: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Extend an Aster spot listen key."""
        return await self._native_private(
            "keep_alive_spot_listen_key",
            self._native_params(listenKey=listenKey),
        )

    async def close_spot_listen_key(
        self, listenKey: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """Close an Aster spot listen key."""
        return await self._native_private(
            "close_spot_listen_key",
            self._native_params(listenKey=listenKey),
        )

    async def create_futures_listen_key(self) -> dict[str, Any] | list[Any]:
        """Create an Aster futures user-data listen key."""
        return await self._native_private("create_futures_listen_key", [])

    async def keep_alive_futures_listen_key(self) -> dict[str, Any] | list[Any]:
        """Extend an Aster futures listen key."""
        return await self._native_private("keep_alive_futures_listen_key", [])

    async def close_futures_listen_key(self) -> dict[str, Any] | list[Any]:
        """Close an Aster futures listen key."""
        return await self._native_private("close_futures_listen_key", [])
