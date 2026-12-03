"""Fund movement and batch endpoint mixins."""

import json
from collections.abc import Mapping
from typing import Any

from ...base.http_manager import BaseHTTPManager


class ClientTransfersHTTP(BaseHTTPManager):
    """Transfers methods moved from Client."""

    private_request: Any
    public_request: Any

    _call: Any
    public_request: Any
    private_request: Any
    address: str | None
    account_index: int | None

    async def get_transfer_updates(
        self,
        address: str | None = None,
        *,
        limit: int | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Get deposits and internal-transfer updates for an address.

        start_time/end_time filter createdAt in epoch microseconds; limit is 1..1000.
        """
        return await self.public_request(
            "get_transfer_updates",
            **{
                "address": address or self.address,
                "accountIndex": self.account_index,
                "limit": limit,
                "from": start_time,
                "to": end_time,
            },
        )

    async def submit_internal_transfer(self, signed_transfer: Mapping[str, Any]) -> Any:  # noqa: ANN401
        """Submit a same-wallet EIP-712-signed collateral transfer, not a withdrawal."""
        return await self.private_request(
            "submit_internal_transfer",
            signed_transfer_json=json.dumps(dict(signed_transfer), separators=(",", ":")),
        )

    async def transfer_between_subaccounts(
        self, *, from_account_index: int, to_account_index: int, amount: str, nonce: str
    ) -> Any:  # noqa: ANN401
        """
        Move collateral between two subaccounts of the configured wallet, signed by the API key.

        POST /v1/transfer with a TransferV1 signature; it executes on submit. amount is an
        integer quote-quantum string (1e9 = $1, at most $20M); nonce is single-use per
        from/to pair, such as str(time.time_ns()). A key scoped to one subaccount can only
        transfer out of it.
        Source: https://docs.arcus.xyz/api-reference/exchange/submit-internal-transfer
        """
        return await self.private_request(
            "transfer_between_subaccounts",
            **{
                "ethereumAddress": self.address,
                "fromAccountIndex": from_account_index,
                "toAccountIndex": to_account_index,
                "amount": amount,
                "nonce": nonce,
            },
        )
