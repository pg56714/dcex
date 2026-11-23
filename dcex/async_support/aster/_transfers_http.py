"""Fund movement and batch endpoint mixins."""

from typing import Any

from ._http_manager import HTTPManager


class AccountHTTPTransfersHTTP(HTTPManager):
    """Transfers methods moved from AccountHTTP."""

    async def transfer_spot_futures(
        self,
        amount: str,
        asset: str,
        clientTranId: str,
        kindType: str,
        market: str = "spot",
    ) -> dict[str, Any] | list[Any]:
        """Transfer assets between the Aster spot and futures wallets."""
        return await self._native_private(
            "transfer_spot_futures",
            self._native_params(
                amount=amount,
                asset=asset,
                clientTranId=clientTranId,
                kindType=kindType,
                market=market,
            ),
        )

    async def get_chain_batch_transfer_history(
        self,
        *,
        client_tran_id: str | None = None,
        status: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        limit: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Batch transfers this account submitted to Aster Chain, with each item's result.

        GET /aster-chain/v3/batch-transfer/history on the Chain host, signed by the API signer.
        client_tran_id alone returns that batch whatever its age; otherwise batches created in
        [start_time, end_time) are returned (default the last 7 days, at most 31). status is I,
        P, S, F or M; limit defaults to 20 (max 100).
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#batch-transfer-history-user_data
        """
        return await self._native_private(
            "get_chain_batch_transfer_history",
            self._native_params(
                clientTranId=client_tran_id,
                status=status,
                startTime=start_time,
                endTime=end_time,
                page=page,
                limit=limit,
            ),
        )


class TradeHTTPTransfersHTTP(HTTPManager):
    """Transfers methods moved from TradeHTTP."""

    async def transfer_sub_account(
        self,
        to_account_address: str,
        asset: str,
        amount: str,
        kind_type: str,
        *,
        from_account_address: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Transfer within one master/sub-account family using the approved agent.

        Aster enforces account-family membership; external transfers are not supported.

        Not verified live: the official signature template includes both user and signer,
        while its parameter notes require only one. This method sends signer only.
        """
        return await self._native_private(
            "transfer_sub_account",
            self._native_params(
                toAccountAddress=to_account_address,
                asset=asset,
                amount=amount,
                kindType=kind_type,
                fromAccountAddress=from_account_address,
            ),
        )

    async def create_prediction_asset_wallet_transfer(
        self, *, amount: str, asset: str, client_tran_id: str, kind_type: str
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v3/asset/wallet/transfer on the prediction host. Use native prediction
        symbols.
        """
        return await self._native_private(
            "create_prediction_asset_wallet_transfer",
            self._native_params(
                amount=amount, asset=asset, clientTranId=client_tran_id, kindType=kind_type
            ),
        )

    async def create_chain_batch_transfer_signed(
        self,
        *,
        client_tran_id: str,
        items: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        POST /aster-chain/v3/batch-transfer: send assets to up to 10 Aster Chain addresses.

        API transfers have no second confirmation; they execute on submit. Sign the URL-encoded
        clientTranId, items, nonce and user with the user's main wallet key (EIP-712), as
        Aster documents; this method forwards those values and the signature unchanged. items
        is the exact JSON array string that was signed ([{"toAddress", "asset", "amount"}],
        optional transferChainId); client_tran_id (20-64 characters) makes the call idempotent.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#batch-transfer-to-addresses-withdraw
        """
        return await self._native_private(
            "create_chain_batch_transfer_signed",
            self._native_params(
                clientTranId=client_tran_id,
                items=items,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )
