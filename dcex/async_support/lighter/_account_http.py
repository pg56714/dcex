"""Lighter async private account HTTP client backed by Rust."""

from typing import Any

from ._http_manager import HTTPManager
from ._transfers_http import AccountHTTPTransfersHTTP
from ._withdrawals_http import AccountHTTPWithdrawalsHTTP


class AccountHTTP(AccountHTTPWithdrawalsHTTP, AccountHTTPTransfersHTTP, HTTPManager):
    """Async HTTP client for Lighter private account APIs."""

    async def create_auth_token(
        self,
        deadline: int | None = None,
        api_key_index: int | None = None,
    ) -> str:
        """Create a Lighter auth token using the configured API private key."""
        return self._auth_token(deadline=deadline, api_key_index=api_key_index)

    async def check_client(self) -> str | None:
        """Verify the configured API key against the Lighter signer client."""
        return await self._native_check_client()

    async def get_account_limits(
        self,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve private Lighter account limits."""
        return await self._native_private("get_account_limits", self._native_params(**locals()))

    async def get_account_active_orders(
        self,
        account_index: int | None = None,
        market_id: int | None = None,
        market_type: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve private Lighter active orders."""
        return await self._native_private(
            "get_account_active_orders",
            self._native_params(**locals()),
        )

    async def get_account_inactive_orders(
        self,
        limit: int,
        account_index: int | None = None,
        market_id: int | None = None,
        ask_filter: int | None = None,
        between_timestamps: str | None = None,
        cursor: str | None = None,
        market_type: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve private Lighter inactive orders."""
        return await self._native_private(
            "get_account_inactive_orders",
            self._native_params(**locals()),
        )

    async def get_notification_history(
        self,
        account_index: int | None = None,
        kind: list[str] | str | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Get an account's notifications (read and unread), newest first.

        GET /api/v1/notification/history. kind takes liquidation, deleverage, announcement,
        cash_flow or price_alert (several allowed); limit is 1..100 (default 20); read-only
        auth tokens work. Source:
        https://docs.lighter.xyz/api/notifications/notification_history

        """
        return await self._native_private(
            "get_notification_history",
            self._native_params(
                account_index=account_index,
                kind=kind if kind is None or isinstance(kind, str) else ",".join(kind),
                cursor=cursor,
                limit=limit,
                authorization=authorization,
            ),
        )

    async def get_account_order_fills(
        self,
        market_id: int,
        between_timestamps: str,
        limit: int,
        account_index: int | None = None,
        cursor: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve an account's fills in one market and time range, newest first.

        GET /api/v1/accountOrderFills. between_timestamps is "start-end" in Unix seconds
        (start before end); limit (1..1000) pages the filled orders. Source:
        https://docs.lighter.xyz/api/orders/accountorderfills

        """
        return await self._native_private(
            "get_account_order_fills", self._native_params(**locals())
        )

    async def get_account_orders(
        self,
        client_order_indexes: str,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve orders by comma-separated client order indexes (up to 20)."""
        return await self._native_private("get_account_orders", self._native_params(**locals()))

    async def get_deposit_history(
        self,
        l1_address: str,
        account_index: int | None = None,
        cursor: str | None = None,
        filter: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter deposit history."""
        return await self._native_private("get_deposit_history", self._native_params(**locals()))

    async def get_export(
        self,
        type_: str,
        account_index: int | None = None,
        market_id: int | None = None,
        start_timestamp: int | None = None,
        end_timestamp: int | None = None,
        side: str | None = None,
        role: str | None = None,
        trade_type: str | None = None,
        aggregate: bool | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Export Lighter trade or funding records."""
        return await self._native_private("get_export", self._native_params(**locals()))

    async def get_l1_metadata(
        self,
        l1_address: str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter L1 metadata."""
        return await self._native_private("get_l1_metadata", self._native_params(**locals()))

    async def get_liquidations(
        self,
        limit: int,
        account_index: int | None = None,
        market_id: int | None = None,
        cursor: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter account liquidations."""
        return await self._native_private("get_liquidations", self._native_params(**locals()))

    async def get_referral_points(
        self,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter referral points."""
        return await self._native_private("get_referral_points", self._native_params(**locals()))

    async def get_referral_user_referrals(
        self,
        l1_address: str,
        cursor: str | None = None,
        stats_start_timestamp: int | None = None,
        stats_end_timestamp: int | None = None,
        limit: int | None = None,
        authorization: str | None = None,
        auth: str | None = None,
        is_eligible: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter user referral records."""
        return await self._native_private(
            "get_referral_user_referrals",
            self._native_params(**locals()),
        )

    async def get_position_funding(
        self,
        limit: int,
        account_index: int | None = None,
        market_id: int | None = None,
        cursor: str | None = None,
        side: str | None = None,
        start_timestamp: int | None = None,
        end_timestamp: int | None = None,
        authorization: str | None = None,
        market_ids: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter position funding records."""
        return await self._native_private("get_position_funding", self._native_params(**locals()))

    async def get_leases(
        self,
        account_index: int | None = None,
        cursor: str | None = None,
        limit: int | None = None,
        authorization: str | None = None,
        auth: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter account leases."""
        return await self._native_private("get_leases", self._native_params(**locals()))

    async def get_partner_stats(
        self,
        account_index: int | None = None,
        start_timestamp: int | None = None,
        end_timestamp: int | None = None,
        period: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter partner statistics."""
        return await self._native_private("get_partner_stats", self._native_params(**locals()))

    async def get_live_points_total(
        self,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve an account's live points total (Robinhood Chain only)."""
        return await self._native_private("get_live_points_total", self._native_params(**locals()))

    async def get_binary_options_pnl(
        self,
        account_index: int | None = None,
        event_id: int | None = None,
        cursor: int | None = None,
        limit: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve realized binary options PnL grouped by event, newest first (Lighter only)."""
        return await self._native_private("get_binary_options_pnl", self._native_params(**locals()))

    async def get_maker_only_api_keys(
        self,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter maker-only API key settings."""
        return await self._native_private(
            "get_maker_only_api_keys",
            self._native_params(**locals()),
        )

    async def get_next_nonce(
        self,
        account_index: int | None = None,
        api_key_index: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve the next nonce for a Lighter API key."""
        return await self._native_private("get_next_nonce", self._native_params(**locals()))

    async def get_guild_membership(
        self,
        *,
        account_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Get your guild, role, membership status and pending requests or invites.

        GET /api/v1/guild/membership; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/membership/guildmembership
        """
        return await self._native_private("get_guild_membership", self._native_params(**locals()))

    async def request_guild_join(
        self,
        *,
        account_index: int,
        guild_id: int,
        source: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Ask to join a guild that accepts applications.

        POST /api/v1/guild/join/request; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/membership/guildjoinrequest
        """
        return await self._native_private("request_guild_join", self._native_params(**locals()))

    async def leave_guild(
        self,
        *,
        account_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Leave your guild. A leader must first transfer leadership in the app.

        POST /api/v1/guild/leave; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/membership/guildleave
        """
        return await self._native_private("leave_guild", self._native_params(**locals()))

    async def get_my_guild_duels(
        self,
        *,
        account_index: int,
        status: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        List your guild's duels, proposals included, by status: active, live, finished or all.

        GET /api/v1/guild/myDuels; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duels/guildmyduels
        """
        return await self._native_private("get_my_guild_duels", self._native_params(**locals()))

    async def get_my_guild_duel(
        self,
        *,
        account_index: int,
        duel_id: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Get one of your guild's duels, with your side's draft roster.

        GET /api/v1/guild/myDuel; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duels/guildmyduel
        """
        return await self._native_private("get_my_guild_duel", self._native_params(**locals()))

    async def create_guild_duel_challenge(
        self,
        *,
        account_index: int,
        metric: str,
        stake_amount: int,
        start_time: int,
        duration_secs: int,
        min_members: int,
        target_guild_id: int | None = None,
        message: str | None = None,
        l1_addresses: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Challenge a guild to a duel (guild leaders only); no target_guild_id makes it open to all.

        stake_amount is in USDC base units (1,000 to 100,000 USDC at 1e6 per USDC), start_time in
        Unix milliseconds and duration_secs a whole number of hours from 48 hours to 7 days.
        metric currently accepts pnl_sqrt_capital only.

        POST /api/v1/guild/duel/challenge; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duel-actions/guildduelchallenge
        """
        return await self._native_private(
            "create_guild_duel_challenge", self._native_params(**locals())
        )

    async def accept_guild_duel(
        self,
        *,
        account_index: int,
        duel_id: int,
        offer_id: int,
        l1_addresses: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Accept a duel's pending offer and lock both rosters; offer_id is `pending_offer.offer_id`.

        POST /api/v1/guild/duel/accept; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duel-actions/guildduelaccept
        """
        return await self._native_private("accept_guild_duel", self._native_params(**locals()))

    async def decline_guild_duel(
        self,
        *,
        account_index: int,
        duel_id: int,
        offer_id: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Decline a duel offer that targets your guild (guild leaders only).

        POST /api/v1/guild/duel/decline; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duel-actions/guilddueldecline
        """
        return await self._native_private("decline_guild_duel", self._native_params(**locals()))

    async def submit_guild_duel_stake(
        self,
        *,
        account_index: int,
        duel_id: int,
        tx_hash: str,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Report an executed USDC stake transfer to the duel escrow by its transaction hash.

        This call reports a transfer; it does not send one.

        POST /api/v1/guild/duel/stake; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duel-actions/guildduelstake
        """
        return await self._native_private(
            "submit_guild_duel_stake", self._native_params(**locals())
        )
