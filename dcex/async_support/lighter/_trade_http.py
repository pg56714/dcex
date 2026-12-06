"""Lighter async signed trading HTTP client backed by Rust."""

import json
from json import dumps
from typing import Any

from ._batch_http import TradeHTTPBatchHTTP
from ._http_manager import HTTPManager
from ._withdrawals_http import TradeHTTPWithdrawalsHTTP


class TradeHTTP(TradeHTTPBatchHTTP, TradeHTTPWithdrawalsHTTP, HTTPManager):
    """Async HTTP client for Lighter signed trading APIs."""

    async def create_rfq(
        self,
        market_index: int,
        direction: int,
        base_amount: str | None = None,
        quote_amount: str | None = None,
        metadata: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Create a request for quote."""
        return await self._native_private("create_rfq", self._native_params(**locals()))

    async def get_rfq(self, rfq_id: int) -> dict[str, Any] | list[Any]:
        """Get a request for quote by ID."""
        return await self._native_private("get_rfq", self._native_params(**locals()))

    async def list_rfqs(
        self,
        account_index: int | None = None,
        status: str | None = None,
        cursor: str | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """List requests for quote."""
        return await self._native_private("list_rfqs", self._native_params(**locals()))

    async def update_rfq(self, rfq_id: int, status: str) -> dict[str, Any] | list[Any]:
        """Update the status of a request for quote."""
        return await self._native_private("update_rfq", self._native_params(**locals()))

    async def send_tx(
        self,
        tx_type: int,
        tx_info: str,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit a signed Lighter transaction."""
        return await self._native_private("send_tx", self._native_params(**locals()))

    async def sign_create_order(
        self,
        market_index: int,
        client_order_index: int,
        base_amount: int,
        price: int,
        is_ask: bool,
        order_type: int,
        time_in_force: int,
        reduce_only: bool = False,
        trigger_price: int = 0,
        order_expiry: int = -1,
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter create-order transaction without submitting it."""
        return await self._native_sign("sign_create_order", self._native_params(**locals()))

    async def create_order(
        self,
        market_index: int,
        client_order_index: int,
        base_amount: int,
        price: int,
        is_ask: bool,
        order_type: int,
        time_in_force: int,
        reduce_only: bool = False,
        trigger_price: int = 0,
        order_expiry: int = -1,
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Create a Lighter order."""
        return await self._native_private("create_order", self._native_params(**locals()))

    async def sign_cancel_order(
        self,
        market_index: int,
        order_index: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter cancel-order transaction without submitting it."""
        return await self._native_sign("sign_cancel_order", self._native_params(**locals()))

    async def cancel_order(
        self,
        market_index: int,
        order_index: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Cancel a Lighter order."""
        return await self._native_private("cancel_order", self._native_params(**locals()))

    async def sign_modify_order(
        self,
        market_index: int,
        order_index: int,
        base_amount: int,
        price: int,
        trigger_price: int = 0,
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        order_version: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter modify-order transaction without submitting it."""
        return await self._native_sign("sign_modify_order", self._native_params(**locals()))

    async def modify_order(
        self,
        market_index: int,
        order_index: int,
        base_amount: int,
        price: int,
        trigger_price: int = 0,
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        order_version: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Modify a Lighter order."""
        return await self._native_private("modify_order", self._native_params(**locals()))

    async def sign_cancel_all_orders(
        self,
        time_in_force: int,
        timestamp_ms: int,
        cancel_all_market_index: int = 255,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter cancel-all-orders transaction without submitting it."""
        return await self._native_sign("sign_cancel_all_orders", self._native_params(**locals()))

    async def cancel_all_orders(
        self,
        time_in_force: int,
        timestamp_ms: int,
        cancel_all_market_index: int = 255,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Cancel all Lighter orders."""
        return await self._native_private("cancel_all_orders", self._native_params(**locals()))

    async def sign_update_leverage(
        self,
        market_index: int,
        fraction: int,
        margin_mode: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter leverage update without submitting it."""
        return await self._native_sign("sign_update_leverage", self._native_params(**locals()))

    async def update_leverage(
        self,
        market_index: int,
        fraction: int,
        margin_mode: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Update Lighter leverage."""
        return await self._native_private("update_leverage", self._native_params(**locals()))

    async def sign_update_margin(
        self,
        market_index: int,
        usdc_amount: int,
        direction: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign a Lighter isolated-margin update without submitting it."""
        return await self._native_sign("sign_update_margin", self._native_params(**locals()))

    async def update_margin(
        self,
        market_index: int,
        usdc_amount: int,
        direction: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Update Lighter isolated margin."""
        return await self._native_private("update_margin", self._native_params(**locals()))

    async def sign_create_grouped_orders(
        self,
        grouping_type: int,
        orders: list[dict[str, Any]],
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """
        Sign OTO (1), OCO (2), or OTOCO (3) as one type-28 transaction.

        Orders use the snake_case fields of create_order. Child orders are
        reduce-only TP/SL orders; OTO/OTOCO children use base_amount=0.
        """
        params = self._native_params(
            **{key: value for key, value in locals().items() if key != "orders"}
        )
        params.append(("orders", dumps(orders, separators=(",", ":"))))
        return await self._native_sign("sign_create_grouped_orders", params)

    async def create_grouped_orders(
        self,
        grouping_type: int,
        orders: list[dict[str, Any]],
        *,
        integrator_account_index: int = 0,
        integrator_taker_fee: int = 0,
        integrator_maker_fee: int = 0,
        self_trade_behavior_mode: int = 0,
        self_trade_equality_mode: int = 0,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Submit OTO (1), OCO (2), or OTOCO (3) as one type-28 transaction.

        Orders use the snake_case fields of create_order. Child orders are
        reduce-only TP/SL orders; OTO/OTOCO children use base_amount=0.
        """
        params = self._native_params(
            **{key: value for key, value in locals().items() if key != "orders"}
        )
        params.append(("orders", dumps(orders, separators=(",", ":"))))
        return await self._native_private("create_grouped_orders", params)

    async def update_account_config(
        self,
        account_trading_mode: int,
        *,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """

        Submit account trading mode (0 or 1) as transaction 41.

        Source:
        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/update_account_config.go

        """
        return await self._native_private("update_account_config", self._native_params(**locals()))

    async def sign_update_account_config(
        self,
        account_trading_mode: int,
        *,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """

        Sign account trading mode (0 or 1) as transaction 41.

        Source:
        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/update_account_config.go

        """
        return await self._native_sign(
            "sign_update_account_config", self._native_params(**locals())
        )

    async def update_account_asset_config(
        self,
        asset_index: int,
        asset_margin_mode: int,
        *,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """

        Submit account asset margin mode (0 disabled, 1 enabled) as transaction 42.

        Source:
        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/update_account_asset_config.go

        """
        return await self._native_private(
            "update_account_asset_config", self._native_params(**locals())
        )

    async def sign_update_account_asset_config(
        self,
        asset_index: int,
        asset_margin_mode: int,
        *,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """

        Sign account asset margin mode (0 disabled, 1 enabled) as transaction 42.

        Source:
        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/update_account_asset_config.go

        """
        return await self._native_sign(
            "sign_update_account_asset_config", self._native_params(**locals())
        )

    async def change_account_tier(
        self, *, account_index: int, new_tier: str, authorization: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/changeAccountTier.

        Source: https://github.com/elliottech/lighter-python/blob/main/lighter/api/account_api.py
        """
        return await self._native_private(
            "change_account_tier",
            self._native_params(
                account_index=account_index, new_tier=new_tier, authorization=authorization
            ),
        )

    async def create_read_only_token(
        self,
        *,
        name: str,
        account_index: int,
        expiry: int,
        sub_account_access: bool,
        authorization: str | None = None,
        scopes: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/tokens/create.

        Source: https://github.com/elliottech/lighter-python/blob/main/lighter/api/account_api.py
        """
        return await self._native_private(
            "create_read_only_token",
            self._native_params(
                name=name,
                account_index=account_index,
                expiry=expiry,
                sub_account_access=sub_account_access,
                authorization=authorization,
                scopes=scopes,
            ),
        )

    async def revoke_read_only_token(
        self, *, token_id: int, account_index: int, authorization: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/tokens/revoke.

        Source: https://github.com/elliottech/lighter-python/blob/main/lighter/api/account_api.py
        """
        return await self._native_private(
            "revoke_read_only_token",
            self._native_params(
                token_id=token_id, account_index=account_index, authorization=authorization
            ),
        )

    async def acknowledge_notification(
        self,
        *,
        account_index: int,
        notif_id: str | None = None,
        ack_all: bool | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Acknowledge one notification (notif_id) or every one (ack_all=True).

        POST /api/v1/notification/ack. Source:
        https://docs.lighter.xyz/api/notifications/notification_ack

        """
        return await self._native_private(
            "acknowledge_notification",
            self._native_params(
                notif_id=notif_id,
                account_index=account_index,
                ack_all=ack_all,
                authorization=authorization,
            ),
        )

    async def create_sub_account(
        self, *, skip_nonce: int = 0, nonce: int | None = None, api_key_index: int | None = None
    ) -> dict[str, Any] | list[Any]:
        """Sign/submit creation of a subaccount by its master account."""
        return await self._native_private("create_sub_account", self._native_params(**locals()))

    async def sign_create_sub_account(
        self, *, skip_nonce: int = 0, nonce: int | None = None, api_key_index: int | None = None
    ) -> tuple[Any, Any, Any, Any]:
        """Sign/submit creation of a subaccount by its master account."""
        return await self._native_sign("sign_create_sub_account", self._native_params(**locals()))

    async def change_api_key_message(
        self,
        *,
        new_pubkey: str,
        nonce: int,
        api_key_index: int | None = None,
        expired_at: int | None = None,
    ) -> str:
        """
        Return the message the account's L1 wallet signs with personal_sign to install new_pubkey.

        Pass its signature and the same nonce, api_key_index and expired_at to
        change_api_key_signed. A 33-byte ECDSA key's message includes expired_at (Unix
        milliseconds, required) and the chain ID; a 40-byte Schnorr key's message has neither.
        """
        if self._native_client is None:
            await self.async_init()
        native = self._native_client
        if native is None:
            raise RuntimeError("The dcex native extension is required.")
        return native.change_api_key_message(new_pubkey, nonce, api_key_index, expired_at)

    async def change_api_key_signed(
        self,
        new_pubkey: str,
        l1_signature: str,
        nonce: int,
        *,
        skip_nonce: int = 0,
        api_key_index: int | None = None,
        expired_at: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Sign and submit an API key change: transaction 54 for a 33-byte ECDSA new_pubkey, 8 for a
        40-byte Schnorr one.

        Lighter checks the transaction against the key it installs, so the client must hold
        new_pubkey's private key for api_key_index; the zero key, which revokes the API key, is
        signed with the client's key of the same kind. l1_signature is the L1 wallet's
        personal_sign of change_api_key_message for the same values. ECDSA key changes need
        expired_at (Unix milliseconds) because the message includes it.
        """
        return await self._native_private("change_api_key_signed", self._native_params(**locals()))

    async def sign_change_api_key_signed(
        self,
        new_pubkey: str,
        l1_signature: str,
        nonce: int,
        *,
        skip_nonce: int = 0,
        api_key_index: int | None = None,
        expired_at: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign the API key change that change_api_key_signed sends, without sending it."""
        return await self._native_sign(
            "sign_change_api_key_signed", self._native_params(**locals())
        )

    async def create_public_pool(
        self,
        *,
        operator_fee: int,
        initial_total_shares: int,
        min_operator_share_rate: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 10. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("create_public_pool", self._native_params(**locals()))

    async def sign_create_public_pool(
        self,
        *,
        operator_fee: int,
        initial_total_shares: int,
        min_operator_share_rate: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 10. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_create_public_pool", self._native_params(**locals()))

    async def update_public_pool(
        self,
        *,
        public_pool_index: int,
        status: int,
        operator_fee: int,
        min_operator_share_rate: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 11. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("update_public_pool", self._native_params(**locals()))

    async def sign_update_public_pool(
        self,
        *,
        public_pool_index: int,
        status: int,
        operator_fee: int,
        min_operator_share_rate: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 11. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_update_public_pool", self._native_params(**locals()))

    async def mint_shares(
        self,
        *,
        public_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 18. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("mint_shares", self._native_params(**locals()))

    async def sign_mint_shares(
        self,
        *,
        public_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 18. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_mint_shares", self._native_params(**locals()))

    async def burn_shares(
        self,
        *,
        public_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 19. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("burn_shares", self._native_params(**locals()))

    async def sign_burn_shares(
        self,
        *,
        public_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 19. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_burn_shares", self._native_params(**locals()))

    async def stake_assets(
        self,
        *,
        staking_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 35. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("stake_assets", self._native_params(**locals()))

    async def sign_stake_assets(
        self,
        *,
        staking_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 35. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_stake_assets", self._native_params(**locals()))

    async def unstake_assets(
        self,
        *,
        staking_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
        price_protection: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit Lighter transaction 36. Amounts use integer shares, not decimal token amounts."""
        return await self._native_private("unstake_assets", self._native_params(**locals()))

    async def sign_unstake_assets(
        self,
        *,
        staking_pool_index: int,
        share_amount: int,
        skip_nonce: int = 0,
        nonce: int | None = None,
        api_key_index: int | None = None,
    ) -> tuple[Any, Any, Any, Any]:
        """Sign Lighter transaction 36. Amounts use integer shares, not decimal token amounts."""
        return await self._native_sign("sign_unstake_assets", self._native_params(**locals()))

    async def submit_lit_lease(
        self,
        *,
        tx_info: str,
        lease_amount: str,
        duration_days: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Submit caller-signed JSON. Lease amounts use raw LIT units (1 LIT = 100000000)."""
        return await self._native_private("submit_lit_lease", self._native_params(**locals()))

    async def buy_volume_quota(
        self,
        *,
        quota: int,
        tx_info: str | None = None,
        tx_hash: str | None = None,
        destination_l1_address: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Buy volume quota with USDC, or claim a pending purchase.

        POST /api/v1/buyVolumeQuota. Pass exactly one of tx_info (a signed L2Transfer of
        quota x 500 USDC base units to the volume quota payment account) or tx_hash (from a
        status=pending answer). quota is at most 15,000,000 per request. Source:
        https://docs.lighter.xyz/api/account/buyvolumequota

        """
        return await self._native_private("buy_volume_quota", self._native_params(**locals()))

    async def create_binary_options_event(
        self,
        *,
        account_index: int,
        title: str,
        start_at: int,
        end_at: int,
        description: str | None = None,
        tag: str | None = None,
        event_kind: str | None = None,
        recurrence_period_seconds: int | None = None,
        metadata: dict[str, Any] | str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Create a binary options event as a slot operator (Lighter only).

        POST /api/v1/event/create. title is 1..100 characters, description up to 500, tag up
        to 100 (required for recurrent events); event_kind is one_off or recurrent with
        recurrence_period_seconds 0 or positive; start_at < end_at in Unix ms (the observed
        period, not the trading window); metadata is a JSON object of at most 16 KiB.
        Sources: https://docs.lighter.xyz/api/binary-options/event-create and
        https://docs.lighter.xyz/developers/binary-options/deploy-events

        """
        return await self._native_private(
            "create_binary_options_event",
            self._native_params(
                account_index=account_index,
                title=title,
                description=description,
                tag=tag,
                event_kind=event_kind,
                recurrence_period_seconds=recurrence_period_seconds,
                start_at=start_at,
                end_at=end_at,
                metadata=None if metadata is None else _json_text(metadata),
                authorization=authorization,
            ),
        )

    async def update_binary_options_event(
        self,
        *,
        event_id: int,
        account_index: int,
        title: str,
        start_at: int,
        end_at: int,
        description: str | None = None,
        tag: str | None = None,
        event_kind: str | None = None,
        recurrence_period_seconds: int | None = None,
        metadata: dict[str, Any] | str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Replace every detail of a binary options event (Lighter only).

        POST /api/v1/event/update takes the event/create fields plus event_id; send the full
        metadata, not a patch. Refused while an attached market is in its trading window.
        Source: https://docs.lighter.xyz/api/binary-options/event-update

        """
        return await self._native_private(
            "update_binary_options_event",
            self._native_params(
                event_id=event_id,
                account_index=account_index,
                title=title,
                description=description,
                tag=tag,
                event_kind=event_kind,
                recurrence_period_seconds=recurrence_period_seconds,
                start_at=start_at,
                end_at=end_at,
                metadata=None if metadata is None else _json_text(metadata),
                authorization=authorization,
            ),
        )

    async def register_binary_options_event_order_book(
        self,
        *,
        account_index: int,
        event_id: int,
        market_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Attach a binary options market (market_index) to an event (Lighter only).

        POST /api/v1/event/registerOrderBook. The account must be the event creator and the
        market's operator. Source: https://docs.lighter.xyz/api/binary-options/event-registerorderbook

        """
        return await self._native_private(
            "register_binary_options_event_order_book", self._native_params(**locals())
        )

    async def export_historical_trades(
        self, *, l1_address: str, date: str, authorization: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """Request a historical export URL; server access requirements apply."""
        return await self._native_private(
            "export_historical_trades",
            self._native_params(
                **{"authorization": authorization, "l1_address": l1_address, "date": date}
            ),
        )

    async def set_account_metadata(
        self,
        *,
        master_account_index: int,
        target_account_index: int,
        api_key_index: int,
        metadata: dict[str, Any] | str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Set JSON metadata (name, description, color) on an account under the same L1 address.

        name and description are at most 256 characters each.
        """
        return await self._native_private(
            "set_account_metadata",
            self._native_params(
                master_account_index=master_account_index,
                target_account_index=target_account_index,
                api_key_index=api_key_index,
                metadata=_json_text(metadata),
                authorization=authorization,
            ),
        )

    async def api_key_restrictions_message(
        self,
        *,
        api_key_index: int,
        public_key: str,
        market_ids: list[int] | str,
        valid_until: int,
        timestamp: int,
        series: list[dict[str, Any]] | str | None = None,
        allowed_ips: list[str] | str | None = None,
        account_index: int | None = None,
    ) -> str:
        """
        Return the message the account's L1 wallet signs with personal_sign (EIP-191).

        Pass the same values to set_api_key_restrictions: lists are signed exactly as that
        method sends them. valid_until and timestamp are Unix seconds.
        """
        if self._native_client is None:
            await self.async_init()
        native = self._native_client
        if native is None:
            raise RuntimeError("The dcex native extension is required.")
        chain_id = native.chain_id()
        account = self.account_index if account_index is None else account_index
        if chain_id is None or account is None:
            raise ValueError("Lighter API key restrictions need an account index and chain ID")
        key = public_key.removeprefix("0x").removeprefix("0X").lower()
        if len(key) not in (66, 80) or any(digit not in "0123456789abcdef" for digit in key):
            raise ValueError(
                "Lighter public_key must be the key's 33-byte ECDSA or 40-byte Schnorr"
                " public key in hex"
            )
        return "\n".join(
            [
                "Set API Key Restrictions",
                "",
                f"account index: {_hex16(account)}",
                f"api key index: {_hex16(api_key_index)}",
                f"pubkey: 0x{key}",
                f"market ids: {_json_text(market_ids)}",
                f"series: {_json_text(series if series is not None else [])}",
                f"allowed ips: {_json_text(allowed_ips if allowed_ips is not None else [])}",
                f"valid until: {_hex16(valid_until)}",
                f"timestamp: {_hex16(timestamp)}",
                f"chainId: {_hex16(chain_id)}",
                "Only sign this message for a trusted client!",
            ]
        )

    async def set_api_key_restrictions(
        self,
        *,
        api_key_index: int,
        public_key: str,
        market_ids: list[int] | str,
        valid_until: int,
        timestamp: int,
        signature: str,
        series: list[dict[str, Any]] | str | None = None,
        allowed_ips: list[str] | str | None = None,
        account_index: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Replace every restriction on one API key: market whitelist, IP whitelist and expiry.

        signature is the L1 wallet's 0x-prefixed personal_sign of api_key_restrictions_message
        for the same values; it authenticates the request, so no auth token is sent. Up to 16
        market ids, series and IPs (no CIDR ranges); valid_until is 0 or at most 180 days ahead.
        """
        return await self._native_private(
            "set_api_key_restrictions",
            self._native_params(
                account_index=account_index,
                api_key_index=api_key_index,
                public_key=public_key,
                market_ids=_json_text(market_ids),
                series=None if series is None else _json_text(series),
                allowed_ips=None if allowed_ips is None else _json_text(allowed_ips),
                valid_until=valid_until,
                timestamp=timestamp,
                signature=signature,
            ),
        )

    async def set_maker_only_api_keys(
        self, *, account_index: int, api_key_indexes: list[int], authorization: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """Replace the complete maker-only key list; an empty list clears restrictions."""
        return await self._native_private(
            "set_maker_only_api_keys",
            self._native_params(
                account_index=account_index,
                api_key_indexes=json.dumps(api_key_indexes, separators=(",", ":")),
                authorization=authorization,
            ),
        )

    async def create_referral_code(
        self,
        *,
        account_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/referral/create.

        https://apidocs.lighter.xyz/reference/referral_create
        """
        return await self._native_private("create_referral_code", self._native_params(**locals()))

    async def get_referral_code(
        self,
        *,
        account_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/v1/referral/get.

        https://apidocs.lighter.xyz/reference/referral_get
        """
        return await self._native_private("get_referral_code", self._native_params(**locals()))

    async def update_referral_kickback(
        self,
        *,
        account_index: int,
        kickback_percentage: str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/referral/kickback/update.

        https://apidocs.lighter.xyz/reference/referral_kickback_update
        """
        return await self._native_private(
            "update_referral_kickback", self._native_params(**locals())
        )

    async def get_referral_stats(
        self,
        *,
        l1_address: str,
        auth: str | None = None,
        is_eligible: bool | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/v1/referral/stats.

        https://apidocs.lighter.xyz/reference/referral_stats
        """
        return await self._native_private("get_referral_stats", self._native_params(**locals()))

    async def update_referral_code(
        self,
        *,
        account_index: int,
        new_referral_code: str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/referral/update.

        https://apidocs.lighter.xyz/reference/referral_update
        """
        return await self._native_private("update_referral_code", self._native_params(**locals()))

    async def use_referral_code(
        self,
        *,
        l1_address: str,
        referral_code: str,
        discord: str | None = None,
        telegram: str | None = None,
        x: str | None = None,
        signature: str | None = None,
        source: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/referral/use.

        Pass signature unchanged when required by the service; this method does not sign a wallet
        message.

        https://apidocs.lighter.xyz/reference/referral_use
        """
        return await self._native_private("use_referral_code", self._native_params(**locals()))

    async def respond_to_rfq(
        self,
        *,
        rfq_id: int,
        status: str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/rfq/respond.

        https://apidocs.lighter.xyz/reference/rfq_respond
        """
        return await self._native_private("respond_to_rfq", self._native_params(**locals()))

    async def approve_integrator(
        self,
        *,
        integrator_account_index: int,
        max_perps_taker_fee: int,
        max_perps_maker_fee: int,
        max_spot_taker_fee: int,
        max_spot_maker_fee: int,
        approval_expiry: int,
        l1_signature: str,
        nonce: int,
        api_key_index: int | None = None,
        skip_nonce: int = 0,
    ) -> dict[str, Any] | list[Any]:
        """
        Submit integrator approval transaction 45; fee ticks use 1,000,000 per 100%.

        l1_signature is the caller-provided Ethereum signature of the official
        GetL1SignatureBody message, using the same nonce, account, key and chain.
        approval_expiry is the SDK millisecond timestamp; zero revokes approval
        and requires all four fee caps to be zero.

        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/approve_integrator.go
        """
        return await self._native_private("approve_integrator", self._native_params(**locals()))

    async def sign_approve_integrator(
        self,
        *,
        integrator_account_index: int,
        max_perps_taker_fee: int,
        max_perps_maker_fee: int,
        max_spot_taker_fee: int,
        max_spot_maker_fee: int,
        approval_expiry: int,
        l1_signature: str,
        nonce: int,
        api_key_index: int | None = None,
        skip_nonce: int = 0,
    ) -> tuple[Any, Any, Any, Any]:
        """
        Sign integrator approval transaction 45; fee ticks use 1,000,000 per 100%.

        l1_signature is the caller-provided Ethereum signature of the official
        GetL1SignatureBody message, using the same nonce, account, key and chain.
        approval_expiry is the SDK millisecond timestamp; zero revokes approval
        and requires all four fee caps to be zero.

        https://github.com/elliottech/lighter-go/blob/main/types/txtypes/approve_integrator.go
        """
        return await self._native_sign("sign_approve_integrator", self._native_params(**locals()))


def _json_text(value: object) -> str:
    """Compact JSON text; a string is taken as already encoded and sent as given."""
    return value if isinstance(value, str) else json.dumps(value, separators=(",", ":"))


def _hex16(value: int) -> str:
    """0x and 16 lowercase hex digits, as the restriction message spells numbers."""
    return f"0x{value:016x}"
