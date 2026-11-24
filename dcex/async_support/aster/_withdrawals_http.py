"""Fund movement and batch endpoint mixins."""

from typing import Any

from ._http_manager import HTTPManager


class MarketHTTPWithdrawalsHTTP(HTTPManager):
    """Withdrawals methods moved from MarketHTTP."""

    _native_public: Any

    _params: Any

    async def get_spot_withdraw_fee(
        self,
        chainId: str,
        asset: str,
    ) -> dict[str, Any] | list[Any]:
        """Estimate the public Aster withdrawal fee without creating a withdrawal."""
        return await self._native_public(
            "get_spot_withdraw_fee",
            self._params(chainId=chainId, asset=asset),
        )

    async def get_chain_withdraw_fee(self, *, chain_id: int, asset: str) -> Any:  # noqa: ANN401
        """Estimate the Aster Chain withdrawal fee for an asset and chain."""
        return await self._native_public(
            "get_chain_withdraw_fee", self._params(chainId=chain_id, asset=asset)
        )


class TradeHTTPWithdrawalsHTTP(HTTPManager):
    """Withdrawals methods moved from TradeHTTP."""

    async def withdraw_spot_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
        signature_type: str | None = None,
        signature_chain_id: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit a wallet-authorized spot withdrawal.

        API withdrawals have no second confirmation; they execute on submit.
        user_nonce and user_signature belong to the wallet authorization and are preserved
        verbatim; the client adds a separate V3 agent nonce/signature.
        Source: https://github.com/asterdex/api-docs/blob/master/demo/aster-deposit-withdrawal.md
        """
        return await self._native_private(
            "withdraw_spot_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
                signatureType=signature_type,
                signatureChainId=signature_chain_id,
            ),
        )

    async def withdraw_spot_solana_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str | None = None,
        user_signature: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit a wallet-authorized spot withdrawal.

        API withdrawals have no second confirmation; they execute on submit.
        user_nonce and user_signature belong to the wallet authorization and are preserved
        verbatim; the client adds a separate V3 agent nonce/signature.
        Source: https://github.com/asterdex/api-docs/blob/master/demo/aster-deposit-withdrawal.md
        """
        return await self._native_private(
            "withdraw_spot_solana_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
            ),
        )

    async def withdraw_futures_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
        signature_type: str | None = None,
        signature_chain_id: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit a wallet-authorized futures withdrawal.

        API withdrawals have no second confirmation; they execute on submit.
        user_nonce and user_signature belong to the wallet authorization and are preserved
        verbatim; the client adds a separate V3 agent nonce/signature.
        Source: https://github.com/asterdex/api-docs/blob/master/demo/aster-deposit-withdrawal.md
        """
        return await self._native_private(
            "withdraw_futures_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
                signatureType=signature_type,
                signatureChainId=signature_chain_id,
            ),
        )

    async def withdraw_futures_solana_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str | None = None,
        user_signature: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Submit a wallet-authorized futures withdrawal.

        API withdrawals have no second confirmation; they execute on submit.
        user_nonce and user_signature belong to the wallet authorization and are preserved
        verbatim; the client adds a separate V3 agent nonce/signature.
        Source: https://github.com/asterdex/api-docs/blob/master/demo/aster-deposit-withdrawal.md
        """
        return await self._native_private(
            "withdraw_futures_solana_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
            ),
        )

    async def withdraw_chain_perp_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
        nonce: int,
        user: str,
        signature: str,
        signature_type: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Withdraw from the Chain perp wallet to an EVM address.

        API withdrawals have no second confirmation; they execute on submit. Aster rejects the API
        signer here: as its 115_perpWithdrawEvm.js demo does, the main wallet signs the whole
        form, nonce and user included, into signature, besides user_signature; this method
        forwards both unchanged. signature_type is EOA (default) or SafeWallet.

        POST /aster-chain/v3/perp/user-withdraw on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#user-withdraw-withdraw
        """
        return await self._native_private(
            "withdraw_chain_perp_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                signatureType=signature_type,
                userSignature=user_signature,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def withdraw_chain_perp_solana_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Withdraw from the Chain perp wallet to a Solana address (chain_id 101).

        API withdrawals have no second confirmation; they execute on submit. As Aster's
        116_perpWithdrawSolana.js demo does, the main wallet signs the whole form and
        user_signature is the Base58 Ed25519 authorization; both are forwarded unchanged.
        The demo signs amount and fee without trailing zeros (1.20 as 1.2): send them as
        signed.

        POST /aster-chain/v3/perp/user-solana-withdraw on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#user-solana-withdraw-withdraw
        """
        return await self._native_private(
            "withdraw_chain_perp_solana_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def withdraw_chain_spot_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
        signature_chain_id: int | None = None,
        signature_type: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Withdraw from the Chain spot wallet to an EVM address.

        API withdrawals have no second confirmation; they execute on submit. user_nonce and
        user_signature carry the wallet's authorization and are sent verbatim; the API signer,
        which needs withdraw permission, signs the request as Aster's 120_spotWithdrawEvm.js demo
        does. signature_chain_id defaults to chain_id; signature_type is EOA or SafeWallet.

        POST /aster-chain/v3/spot/user-withdraw on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#user-withdraw-withdraw-1
        """
        return await self._native_private(
            "withdraw_chain_spot_signed",
            self._native_params(
                chainId=chain_id,
                signatureChainId=signature_chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                signatureType=signature_type,
                userSignature=user_signature,
            ),
        )

    async def withdraw_chain_spot_solana_signed(
        self,
        *,
        chain_id: int,
        asset: str,
        amount: str,
        fee: str,
        receiver: str,
        user_nonce: str,
        user_signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Withdraw from the Chain spot wallet to a Solana address (chain_id 101).

        API withdrawals have no second confirmation; they execute on submit. user_signature is the
        wallet's Base58 Ed25519 authorization, sent verbatim; the API signer signs the request as
        Aster's 121_spotWithdrawSolana.js demo does. The demo signs amount and fee without
        trailing zeros (1.20 as 1.2): send them as signed.

        POST /aster-chain/v3/spot/user-solana-withdraw on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#user-solana-withdraw-withdraw-1
        """
        return await self._native_private(
            "withdraw_chain_spot_solana_signed",
            self._native_params(
                chainId=chain_id,
                asset=asset,
                amount=amount,
                fee=fee,
                receiver=receiver,
                userNonce=user_nonce,
                userSignature=user_signature,
            ),
        )
