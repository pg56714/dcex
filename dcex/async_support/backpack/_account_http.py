"""Backpack private account async HTTP client."""

from typing import Any

from ..._operation_guards import require_scope
from ._http_manager import HTTPManager
from ._withdrawals_http import AccountHTTPWithdrawalsHTTP


class AccountHTTP(AccountHTTPWithdrawalsHTTP, HTTPManager):
    """Async HTTP client for Backpack private account operations."""

    async def get_account(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack account settings and limits."""
        return await self._native_private("get_account", [])

    async def update_account(
        self,
        leverageLimit: str | None = None,
        autoLend: bool | None = None,
        autoRepayBorrows: bool | None = None,
        autoBorrowSettlements: bool | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Update Backpack account settings (the only way to set perps leverage)."""
        return await self._native_private(
            "update_account",
            self._native_params(**locals()),
        )

    async def get_max_borrow_quantity(self, symbol: str) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack max borrow quantity."""
        return await self._native_private(
            "get_max_borrow_quantity",
            self._native_params(symbol=symbol),
        )

    async def get_max_order_quantity(
        self,
        symbol: str,
        side: str,
        price: str | None = None,
        reduceOnly: bool | None = None,
        autoBorrow: bool | None = None,
        autoBorrowRepay: bool | None = None,
        autoLendRedeem: bool | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack max order quantity."""
        return await self._native_private(
            "get_max_order_quantity",
            self._native_params(**locals()),
        )

    async def get_borrow_lend_positions(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend positions."""
        return await self._native_private("get_borrow_lend_positions", [])

    async def get_borrow_history(
        self,
        type_: str | None = None,
        sources: str | None = None,
        positionId: str | None = None,
        symbol: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        sortDirection: str | None = None,
        from_: int | None = None,
        to: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve borrow/lend operations; from_ (inclusive) and to (exclusive) are Unix ms."""
        return await self._native_private(
            "get_borrow_history",
            self._native_params(**locals()),
        )

    async def get_interest_history(
        self,
        asset: str | None = None,
        symbol: str | None = None,
        positionId: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        source: str | None = None,
        sortDirection: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend interest history."""
        return await self._native_private(
            "get_interest_history",
            self._native_params(**locals()),
        )

    async def get_borrow_position_history(
        self,
        symbol: str | None = None,
        side: str | None = None,
        state: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        sortDirection: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend position history."""
        return await self._native_private(
            "get_borrow_position_history",
            self._native_params(**locals()),
        )

    async def get_balances(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack balances."""
        return await self._native_private("get_balances", [])

    async def convert_dust(
        self, symbol: str | None = None, *, all_symbols: bool = False
    ) -> dict[str, Any] | list[Any] | str:
        """Convert one asset's dust balance to USDC, or every dust balance with all_symbols=True."""
        require_scope(symbol, all_symbols)
        return await self._native_private(
            "convert_dust", self._native_params(symbol=symbol, all_symbols=all_symbols)
        )

    async def get_private_collateral(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack private collateral data."""
        return await self._native_private("get_private_collateral", [])

    async def get_deposits(
        self,
        from_: int | None = None,
        to: int | None = None,
        limit: int | None = None,
        offset: int | None = None,
        excludePlatform: bool | None = None,
        transactionHash: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack deposit history."""
        return await self._native_private(
            "get_deposits",
            self._native_params(**locals()),
        )

    async def get_deposit_address(self, blockchain: str) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack deposit address for a blockchain."""
        return await self._native_private(
            "get_deposit_address",
            self._native_params(blockchain=blockchain),
        )

    async def get_dust_conversion_history(
        self,
        id: int | None = None,
        symbol: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        sortDirection: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack dust conversion history."""
        return await self._native_private(
            "get_dust_conversion_history",
            self._native_params(**locals()),
        )

    async def get_settlement_history(
        self,
        limit: int | None = None,
        offset: int | None = None,
        source: str | None = None,
        sortDirection: str | None = None,
        from_: int | None = None,
        to: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve settlements; from_ (inclusive) and to (exclusive) are Unix ms."""
        return await self._native_private(
            "get_settlement_history",
            self._native_params(**locals()),
        )
