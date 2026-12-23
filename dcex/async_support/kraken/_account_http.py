"""Kraken private account async HTTP client."""

from json import dumps
from typing import Any

from ._http_manager import HTTPManager
from ._transfers_http import AccountHTTPTransfersHTTP
from ._withdrawals_http import AccountHTTPWithdrawalsHTTP


class AccountHTTP(AccountHTTPTransfersHTTP, AccountHTTPWithdrawalsHTTP, HTTPManager):
    """Async HTTP client for Kraken private account operations."""

    async def get_earn_strategies(
        self,
        *,
        ascending: bool | None = None,
        asset: str | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        lock_type: list[str] | tuple[str, ...] | None = None,
    ) -> dict[str, Any]:
        """List Earn strategies available to this Kraken account."""
        return await self._native_private(
            "get_earn_strategies",
            self._native_params(
                ascending=ascending,
                asset=asset,
                cursor=cursor,
                limit=limit,
                lock_type=lock_type,
            ),
        )

    async def get_earn_allocations(
        self,
        *,
        ascending: bool | None = None,
        converted_asset: str | None = None,
        cursor: str | None = None,
        hide_zero_allocations: bool | None = None,
        limit: int | None = None,
    ) -> dict[str, Any]:
        """List this account's Kraken Earn allocations."""
        return await self._native_private(
            "get_earn_allocations",
            self._native_params(
                ascending=ascending,
                converted_asset=converted_asset,
                cursor=cursor,
                hide_zero_allocations=hide_zero_allocations,
                limit=limit,
            ),
        )

    async def allocate_earn_funds(self, strategy_id: str, amount: str) -> dict[str, Any]:
        """Allocate funds to a Kraken Earn strategy."""
        return await self._native_private(
            "allocate_earn_funds",
            self._native_params(strategy_id=strategy_id, amount=amount),
        )

    async def deallocate_earn_funds(self, strategy_id: str, amount: str) -> dict[str, Any]:
        """Deallocate funds from a Kraken Earn strategy."""
        return await self._native_private(
            "deallocate_earn_funds",
            self._native_params(strategy_id=strategy_id, amount=amount),
        )

    async def get_earn_allocation_status(self, strategy_id: str) -> dict[str, Any]:
        """Return the latest allocation status for an Earn strategy."""
        return await self._native_private(
            "get_earn_allocation_status",
            self._native_params(strategy_id=strategy_id),
        )

    async def get_earn_deallocation_status(self, strategy_id: str) -> dict[str, Any]:
        """Return the latest deallocation status for an Earn strategy."""
        return await self._native_private(
            "get_earn_deallocation_status",
            self._native_params(strategy_id=strategy_id),
        )

    async def get_spot_account_balance(
        self,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        assetVersion: int | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot account balances; assetVersion=1 keys them by display names."""
        return await self._native_private(
            "get_spot_account_balance",
            self._native_params(
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                assetVersion=assetVersion,
            ),
        )

    async def get_spot_trade_balance(
        self,
        asset: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot trade balance."""
        return await self._native_private(
            "get_spot_trade_balance",
            self._native_params(
                asset=asset, rebase_multiplier=rebase_multiplier, account_id=account_id
            ),
        )

    async def get_spot_open_positions(
        self,
        txid: str | None = None,
        docalcs: bool | None = None,
        consolidation: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot margin open positions."""
        return await self._native_private(
            "get_spot_open_positions",
            self._native_params(
                txid=txid,
                docalcs=docalcs,
                consolidation=consolidation,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
            ),
        )

    async def get_spot_ledgers(
        self,
        asset: str | list[dict[str, str]] | None = None,
        aclass: str | None = None,
        type_: str | None = None,
        start: int | str | None = None,
        end: int | str | None = None,
        ofs: int | None = None,
        without_count: bool | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        with_cursor: bool | None = None,
        cursor: str | None = None,
        refids: list[dict[str, str]] | None = None,
        quote: dict[str, str] | None = None,
    ) -> dict[str, Any]:
        """
        Retrieve Kraken spot ledger entries.

        ``asset`` is ``all``, a comma-separated list or a list of ``{"asset", "aclass"}``.
        ``refids`` keeps the entries of up to 10 ``{"type": "trade" | "flexline", "id"}``.
        ``quote``, such as ``{"asset": "USD", "aclass": "currency"}``, adds ``quoted_amount``
        and ``quoted_fee`` to each entry.
        """
        return await self._native_private(
            "get_spot_ledgers",
            self._native_params(
                asset=dumps(asset) if isinstance(asset, list) else asset,
                aclass=aclass,
                type_=type_,
                start=start,
                end=end,
                ofs=ofs,
                without_count=without_count,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                with_cursor=with_cursor,
                cursor=cursor,
                refids=dumps(refids) if refids is not None else None,
                quote=dumps(quote) if quote is not None else None,
            ),
        )

    async def get_spot_trade_volume(
        self,
        pair: str | None = None,
        fee_info: bool | None = None,
        fee_schedule: bool | None = None,
        rebase_multiplier: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot trade volume and optional fee info."""
        return await self._native_private(
            "get_spot_trade_volume",
            self._native_params(
                pair=pair,
                fee_info=fee_info,
                fee_schedule=fee_schedule,
                rebase_multiplier=rebase_multiplier,
            ),
        )

    async def get_futures_accounts(self) -> dict[str, Any]:
        """Retrieve Kraken Futures wallets/accounts."""
        return await self._native_private("get_futures_accounts", [])

    async def get_futures_open_positions(self) -> dict[str, Any]:
        """Retrieve Kraken Futures open positions."""
        return await self._native_private("get_futures_open_positions", [])

    async def get_futures_fills(
        self,
        lastFillTime: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures account fills."""
        return await self._native_private(
            "get_futures_fills",
            self._native_params(lastFillTime=lastFillTime),
        )
