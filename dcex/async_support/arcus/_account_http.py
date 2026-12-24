# ruff: noqa: ANN401
"""Arcus HTTP implementation mixins."""

import json
from collections.abc import Sequence
from typing import Any

from ...arcus._request_params import _params
from ._http_manager import HTTPManager, SpotHTTPManager


class AccountHTTP(HTTPManager):
    """Arcus perpetual account methods."""

    async def get_account(self, address: str | None = None) -> Any:  # noqa: ANN401
        """Get a wallet account snapshot."""
        return await self.public_request(
            "get_account", address=address or self.address, accountIndex=self.account_index
        )

    async def get_positions(self, address: str | None = None, *, market: str | None = None) -> Any:  # noqa: ANN401
        """Get open positions for an address; market (name or numeric ID) narrows to one."""
        return await self.public_request(
            "get_positions",
            address=address or self.address,
            accountIndex=self.account_index,
            market=market,
        )

    async def get_open_orders(
        self,
        address: str | None = None,
        *,
        market: str | None = None,
        status: str | Sequence[str] | None = None,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get open orders for an address.

        start_time/end_time filter createdAt in epoch microseconds; limit is 1..1000.
        """
        return await self.public_request(
            "get_open_orders",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index,
                "market": market,
                "status": status if isinstance(status, str) or status is None else ",".join(status),
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def get_order_status(self, order_id: str, address: str | None = None) -> Any:  # noqa: ANN401
        """Get the current status of one order."""
        return await self.public_request(
            "get_order_status",
            order_id=order_id,
            address=address or self.address,
            accountIndex=self.account_index,
        )

    async def get_fills(
        self,
        address: str | None = None,
        *,
        market: str | None = None,
        role: str | None = None,
        side: str | None = None,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get account fills; role is MAKER or TAKER and side BUY or SELL.

        start_time/end_time filter createdAt in epoch microseconds (the last 30 days when
        start_time is omitted); limit is 1..1000.
        """
        return await self.public_request(
            "get_fills",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index,
                "market": market,
                "role": role,
                "side": side,
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def get_spot_positions(self, address: str | None = None) -> Any:  # noqa: ANN401
        """
        GET /v1/spotPositions: open spot collateral positions, keyed by spot market ID.

        Source: https://docs.arcus.xyz/api-reference/public/get-spot-positions
        """
        return await self.public_request(
            "get_spot_positions",
            address=address or self.address,
            accountIndex=self.account_index,
        )

    async def get_spot_fills(
        self,
        address: str | None = None,
        *,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/spotFills: collateral seizures and loan settlements, latest first.

        start_time/end_time are epoch microseconds; limit is 1..1000 (default 1000).
        Source: https://docs.arcus.xyz/api-reference/public/get-spot-fills
        """
        return await self.public_request(
            "get_spot_fills",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index,
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def get_interest_payments(
        self,
        address: str | None = None,
        *,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/interest: borrow interest settlements, latest first (30 days by default).

        start_time/end_time are epoch microseconds; limit is 1..1000 (default 1000).
        Source: https://docs.arcus.xyz/api-reference/public/get-interest-payments
        """
        return await self.public_request(
            "get_interest_payments",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index,
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def get_leverages(self, address: str | None = None, *, market: str | None = None) -> Any:  # noqa: ANN401
        """Get effective leverage and margin mode across markets, or one market."""
        return await self.public_request(
            "get_leverages",
            address=address or self.address,
            accountIndex=self.account_index,
            market=market,
        )

    async def adjust_isolated_margin(self, product_symbol: str, amount: str) -> Any:  # noqa: ANN401
        """Move signed dollar amount between cross collateral and an isolated leg."""
        return await self.private_request(
            "adjust_isolated_margin", product_symbol=product_symbol, amount=amount
        )

    async def settle_loan(self, *, spot_asset_id: int, max_quantity: str, min_price: str) -> Any:  # noqa: ANN401
        """
        POST /v1/settleLoan: sell spot collateral to repay the loan; it executes on submit.

        spot_asset_id comes from get_spot_assets. Arcus sells at most max_quantity (asset
        units), never below min_price (USD per unit) and never more than the loan needs.
        Source:
        https://docs.arcus.xyz/api-reference/exchange/sell-spot-collateral-to-settle-the-accounts-loan
        """
        return await self.private_request(
            "settle_loan", spotAssetId=spot_asset_id, maxQuantity=max_quantity, minPrice=min_price
        )

    async def set_leverage(
        self, product_symbol: str, leverage: int, *, isolated: bool | None = None
    ) -> Any:  # noqa: ANN401
        """Request a leverage or margin-mode change for one market."""
        return await self.private_request(
            "set_leverage", product_symbol=product_symbol, leverage=leverage, isolated=isolated
        )

    async def get_account_stats(
        self,
        *,
        address: str | None = None,
        include: str | Sequence[str] | None = None,
        windows: str | Sequence[str] | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/account/stats; time bounds use epoch microseconds.

        Source: https://docs.arcus.xyz/api-reference/public/get-account-stats.md
        """
        return await self.public_request(
            "get_account_stats",
            **{
                "address": address or self.address,
                "include": include
                if isinstance(include, str) or include is None
                else ",".join(include),
                "windows": windows
                if isinstance(windows, str) or windows is None
                else ",".join(windows),
            },
        )

    async def get_rate_limit(
        self, *, address: str | None = None, account_index: int | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/rateLimit; time bounds use epoch microseconds.

        Source: https://docs.arcus.xyz/api-reference/public/get-current-rate-limit-usage.md
        """
        return await self.public_request(
            "get_rate_limit",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index if account_index is None else account_index,
            },
        )

    async def get_fill(
        self, *, trade_id: str, address: str | None = None, account_index: int | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/fill/{tradeId}; time bounds use epoch microseconds.

        Source: https://docs.arcus.xyz/api-reference/public/get-fill-by-id.md
        """
        return await self.public_request(
            "get_fill",
            **{
                "trade_id": trade_id,
                "address": address or self.address,
                "accountIndex": self.account_index if account_index is None else account_index,
            },
        )

    async def get_order_history(
        self,
        *,
        address: str | None = None,
        account_index: int | None = None,
        market: str | None = None,
        side: str | None = None,
        status: str | Sequence[str] | None = None,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/orders; time bounds use epoch microseconds.

        Source: https://docs.arcus.xyz/api-reference/public/get-order-history.md
        """
        return await self.public_request(
            "get_order_history",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index if account_index is None else account_index,
                "market": market,
                "side": side,
                "status": status if isinstance(status, str) or status is None else ",".join(status),
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def get_portfolio_history(
        self, *, address: str | None = None, account_index: int | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v1/portfolio; time bounds use epoch microseconds.

        Source: https://docs.arcus.xyz/api-reference/public/get-portfolio-history.md
        """
        return await self.public_request(
            "get_portfolio_history",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index if account_index is None else account_index,
            },
        )

    async def get_api_keys(
        self,
        *,
        address: str | None = None,
        account_index: int | None = None,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        List API keys; omitting account_index lists every subaccount scope.

        start_time/end_time filter createdAt in epoch milliseconds; limit is 1..1000.
        """
        return await self.public_request(
            "get_api_keys",
            **{
                "address": address or self.address,
                "accountIndex": account_index,
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def create_api_key_signed(self, body: dict[str, Any]) -> Any:  # noqa: ANN401
        """
        Submit a caller wallet-authorized API key creation body unchanged.

        Sign the EIP-712 payload specified by the Arcus onboarding documentation.
        The trading API key cannot authorize this wallet operation.
        """
        return await self.private_request(
            "create_api_key_signed", body=json.dumps(body, separators=(",", ":"), allow_nan=False)
        )

    async def revoke_api_key_signed(self, body: dict[str, Any]) -> Any:  # noqa: ANN401
        """Revoke an API key with a caller wallet-authorized signed body."""
        return await self.private_request(
            "revoke_api_key_signed", body=json.dumps(body, separators=(",", ":"), allow_nan=False)
        )


class SpotAccountHTTP(SpotHTTPManager):
    """Arcus spot account methods."""

    async def get_native_balance(self, address: str | None = None) -> Any:  # noqa: ANN401
        """Read the Robinhood Chain ETH balance in wei, without a Perps API key."""
        return await self._call("public_request", "get_native_balance", _params(address=address))

    async def get_token_balance(self, token: str, address: str | None = None) -> Any:  # noqa: ANN401
        """Read an ERC-20 balance in atomic units."""
        return await self._call(
            "public_request", "get_token_balance", _params(token=token, address=address)
        )

    async def get_balances(
        self,
        address: str | None = None,
        *,
        tokens: list[str | dict[str, Any]] | None = None,
        include_wrapped: bool = True,
    ) -> Any:  # noqa: ANN401
        """Read ETH, listed tokens, and their wrapped representations by default."""
        return await self._call(
            "public_request",
            "get_balances",
            _params(
                address=address,
                tokens_json=None if tokens is None else json.dumps(tokens),
                include_wrapped=None if include_wrapped else False,
            ),
        )

    async def get_allowance(
        self, token: str, address: str | None = None, *, spender: str | None = None
    ) -> Any:  # noqa: ANN401
        """Read token allowance; the default spender is canonical Permit2."""
        return await self._call(
            "public_request",
            "get_allowance",
            _params(token=token, address=address, spender=spender),
        )

    async def get_trade_history(
        self,
        from_block: int,
        to_block: int | None = None,
        *,
        address: str | None = None,
        token_in: str | None = None,
        token_out: str | None = None,
        swap_shell: str | None = None,
    ) -> Any:  # noqa: ANN401
        """Read SwapShell fills for a bounded block range; page large histories."""
        return await self._call(
            "public_request",
            "get_trade_history",
            _params(
                from_block=from_block,
                to_block=to_block,
                address=address,
                token_in=token_in,
                token_out=token_out,
                swap_shell=swap_shell,
            ),
        )
