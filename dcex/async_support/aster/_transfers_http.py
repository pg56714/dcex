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

    async def get_chain_account_status(self) -> Any:  # noqa: ANN401
        """
        Privacy status of this Aster Chain account: PUBLIC or PRIVATE.

        GET /aster-chain/v3/account/status on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-account-status-user_data
        """
        return await self._native_private(
            "get_chain_account_status",
            self._native_params(),
        )

    async def set_chain_account_status(
        self,
        *,
        status: str,
    ) -> Any:  # noqa: ANN401
        """
        Set the account's privacy status (PUBLIC or PRIVATE); Aster broadcasts it to the chain.

        POST /aster-chain/v3/account/modify-status on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#modify-account-status-trade
        """
        return await self._native_private(
            "set_chain_account_status",
            self._native_params(
                status=status,
            ),
        )

    async def get_chain_staking_account_status(self) -> Any:  # noqa: ANN401
        """
        Staking account status of this Aster Chain account.

        GET /aster-chain/v3/staking/stakeAccountStatus on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-staking-account-status-user_data
        """
        return await self._native_private(
            "get_chain_staking_account_status",
            self._native_params(),
        )

    async def get_chain_my_staking(self) -> Any:  # noqa: ANN401
        """
        This account's stakes with each validator.

        GET /aster-chain/v3/staking/myStaking on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-my-staking-user_data
        """
        return await self._native_private(
            "get_chain_my_staking",
            self._native_params(),
        )

    async def get_chain_claimable_rewards(self) -> Any:  # noqa: ANN401
        """
        Staking rewards this account can claim.

        GET /aster-chain/v3/staking/claimableRewards on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-claimable-rewards-user_data
        """
        return await self._native_private(
            "get_chain_claimable_rewards",
            self._native_params(),
        )

    async def get_chain_spot_deposit_address(
        self,
        *,
        network: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        This account's Aster Chain spot deposit address; network defaults to SUI.

        GET /aster-chain/v3/spot/user-deposit-address on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-user-deposit-address-user_data
        """
        return await self._native_private(
            "get_chain_spot_deposit_address",
            self._native_params(
                network=network,
            ),
        )

    async def get_chain_perp_withdraw_info(self) -> Any:  # noqa: ANN401
        """
        Perp withdrawal information for this account.

        GET /aster-chain/v3/perp/user-withdraw-info on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#get-withdraw-info-user_data
        """
        return await self._native_private(
            "get_chain_perp_withdraw_info",
            self._native_params(),
        )

    async def get_chain_perp_deposit_withdraw_history(
        self,
        *,
        chain_id: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Perp deposit and withdrawal history, optionally for one chain_id.

        GET /aster-chain/v3/perp/deposit-withdraw-history on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#depositwithdraw-history-user_data
        """
        return await self._native_private(
            "get_chain_perp_deposit_withdraw_history",
            self._native_params(
                chainId=chain_id,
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

    async def create_chain_transfer_signed(
        self,
        *,
        asset: str,
        amount: str,
        to_address: str,
        nonce: int,
        user: str,
        signature: str,
        client_tran_id: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        Send an asset to another registered Aster Chain address.

        API transfers have no second confirmation; they execute on submit. Sign asset, amount,
        toAddress, clientTranId (if sent), nonce and user with the user's main wallet key
        (EIP-712) as Aster's 105_chainTransfer.js demo does; this method forwards the signed form
        unchanged.

        POST /aster-chain/v3/transfer on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#transfer-to-address-withdraw
        """
        return await self._native_private(
            "create_chain_transfer_signed",
            self._native_params(
                asset=asset,
                amount=amount,
                toAddress=to_address,
                clientTranId=client_tran_id,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def transfer_chain_perp_wallet(
        self,
        *,
        asset: str,
        amount: str,
        client_tran_id: str,
        kind_type: str,
    ) -> Any:  # noqa: ANN401
        """
        Move an asset between this account's Chain spot and perp wallets.

        kind_type is SPOT_FUTURE (spot to perp) or FUTURE_SPOT (perp to spot). Signed by the API
        signer, as Aster's 119_perpWalletTransfer.js demo does.

        POST /aster-chain/v3/perp/wallet/transfer on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#wallet-transfer-trade
        """
        return await self._native_private(
            "transfer_chain_perp_wallet",
            self._native_params(
                asset=asset,
                amount=amount,
                clientTranId=client_tran_id,
                kindType=kind_type,
            ),
        )

    async def transfer_chain_spot_wallet(
        self,
        *,
        asset: str,
        amount: str,
        client_tran_id: str,
        kind_type: str,
    ) -> Any:  # noqa: ANN401
        """
        Move an asset between this account's Chain spot and perp wallets (spot endpoint).

        kind_type is SPOT_FUTURE (spot to perp) or FUTURE_SPOT (perp to spot). Signed by the API
        signer, as Aster's 122_spotWalletTransfer.js demo does.

        POST /aster-chain/v3/spot/wallet/transfer on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#wallet-transfer-trade-1
        """
        return await self._native_private(
            "transfer_chain_spot_wallet",
            self._native_params(
                asset=asset,
                amount=amount,
                clientTranId=client_tran_id,
                kindType=kind_type,
            ),
        )

    async def create_chain_staking_signed(
        self,
        *,
        validator_address: str,
        stake_amount: str,
        period_code: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Stake with a validator for a lock period (26_WEEKS, 52_WEEKS, 104_WEEKS, 156_WEEKS or
        208_WEEKS).

        Sign the form, nonce and user included, with the user's main wallet key (EIP-712) as
        Aster's 109_stakingCreate.js demo does; this method forwards it unchanged.

        POST /aster-chain/v3/staking/create on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#create-staking-trade
        """
        return await self._native_private(
            "create_chain_staking_signed",
            self._native_params(
                validatorAddress=validator_address,
                stakeAmount=stake_amount,
                periodCode=period_code,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def deposit_chain_stake_signed(
        self,
        *,
        validator_address: str,
        stake_amount: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Add to an existing stake with a validator.

        Sign the form, nonce and user included, with the user's main wallet key (EIP-712) as
        Aster's staking demos do; this method forwards it unchanged.

        POST /aster-chain/v3/staking/deposit on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#deposit-stake-trade
        """
        return await self._native_private(
            "deposit_chain_stake_signed",
            self._native_params(
                validatorAddress=validator_address,
                stakeAmount=stake_amount,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def update_chain_staking_lock_period_signed(
        self,
        *,
        period_code: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Extend the stake's lock period; the new period_code must be longer than the current one.

        Sign the form, nonce and user included, with the user's main wallet key (EIP-712) as
        Aster's staking demos do; this method forwards it unchanged.

        POST /aster-chain/v3/staking/updateLockPeriod on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#update-lock-period-trade
        """
        return await self._native_private(
            "update_chain_staking_lock_period_signed",
            self._native_params(
                periodCode=period_code,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )

    async def claim_chain_staking_rewards_signed(
        self,
        *,
        requested_amount: str,
        nonce: int,
        user: str,
        signature: str,
    ) -> Any:  # noqa: ANN401
        """
        Claim staking rewards, up to the claimable balance.

        Sign the form, nonce and user included, with the user's main wallet key (EIP-712) as
        Aster's 112_stakingClaimRewards.js demo does; this method forwards it unchanged.

        POST /aster-chain/v3/staking/claimRewards on the Chain host.
        Source: https://github.com/asterdex/api-docs/blob/master/V3%28Recommended%29/EN/aster-chain.md#claim-rewards-trade
        """
        return await self._native_private(
            "claim_chain_staking_rewards_signed",
            self._native_params(
                requestedAmount=requested_amount,
                nonce=nonce,
                user=user,
                signature=signature,
            ),
        )
