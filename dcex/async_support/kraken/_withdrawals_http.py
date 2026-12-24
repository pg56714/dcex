"""Fund movement and batch endpoint mixins."""

from json import dumps
from typing import Any

from ._http_manager import HTTPManager


class TradeHTTPWithdrawalsHTTP(HTTPManager):
    """Withdrawals methods moved from TradeHTTP."""

    async def create_funding_withdrawal(
        self, *, body: dict[str, Any], account_id: str | None = None, otp: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        POST /funding/v1/withdrawals.

        API withdrawals have no second confirmation; they execute on submit. Uses the documented
        API-Nonce header and signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/create-funding-withdrawal
        """
        return await self._native_private(
            "create_funding_withdrawal",
            self._native_params(
                account_id=account_id,
                body=dumps(body, separators=(",", ":"), allow_nan=False),
                otp=otp,
            ),
        )

    async def get_funding_withdrawal_limits(
        self,
        *,
        asset_class: str,
        asset: str,
        preferred_asset: dict[str, Any] | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/limits/withdrawal/{asset_class}/{asset}.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-withdrawal-limits
        """
        return await self._native_private(
            "get_funding_withdrawal_limits",
            self._native_params(
                asset_class=asset_class,
                asset=asset,
                preferred_asset=dumps(preferred_asset, separators=(",", ":"), allow_nan=False)
                if preferred_asset is not None
                else None,
                account_id=account_id,
                otp=otp,
            ),
        )

    async def get_funding_withdrawals(
        self,
        *,
        asset: dict[str, Any] | None = None,
        scope: dict[str, Any] | None = None,
        status: str | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        start_time: str | None = None,
        end_time: str | None = None,
        rebase_multiplier: str | None = None,
        account_id: str | None = None,
        otp: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /funding/v1/withdrawals.

        Requires the corresponding account permission. Uses the documented API-Nonce header and
        signs the complete path including its query.
        Source: https://docs.kraken.com/api-reference/funding-beta/list-funding-withdrawals
        """
        return await self._native_private(
            "get_funding_withdrawals",
            self._native_params(
                asset=dumps(asset, separators=(",", ":"), allow_nan=False)
                if asset is not None
                else None,
                scope=dumps(scope, separators=(",", ":"), allow_nan=False)
                if scope is not None
                else None,
                status=status,
                cursor=cursor,
                limit=limit,
                start_time=start_time,
                end_time=end_time,
                rebase_multiplier=rebase_multiplier,
                account_id=account_id,
                otp=otp,
            ),
        )
