"""Lighter async public market-data HTTP client backed by Rust."""

import json
from typing import Any

from ._batch_http import MarketHTTPBatchHTTP
from ._http_manager import HTTPManager
from ._withdrawals_http import MarketHTTPWithdrawalsHTTP


class MarketHTTP(MarketHTTPWithdrawalsHTTP, MarketHTTPBatchHTTP, HTTPManager):
    """Async HTTP client for Lighter public REST APIs."""

    async def get_info(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter API service info."""
        return await self._native_public("get_info", self._native_params(**locals()))

    async def get_status(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter API service status."""
        return await self._native_public("get_status", self._native_params(**locals()))

    async def get_announcement(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter announcements."""
        return await self._native_public("get_announcement", self._native_params(**locals()))

    async def get_order_book_details(
        self,
        market_id: int | None = None,
        filter: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter order book metadata."""
        return await self._native_public("get_order_book_details", self._native_params(**locals()))

    async def get_order_books(
        self,
        market_id: int | None = None,
        filter: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter order books."""
        return await self._native_public("get_order_books", self._native_params(**locals()))

    async def get_order_book_orders(
        self,
        market_id: int,
        limit: int,
        n_sig_figs: int | None = None,
        mantissa: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve Lighter order book orders.

        n_sig_figs (2..6) groups price levels by significant figures of the mid price;
        mantissa (1, 2 or 5) multiplies the group size and needs n_sig_figs 5 or 6.
        """
        return await self._native_public("get_order_book_orders", self._native_params(**locals()))

    async def get_recent_trades(
        self,
        market_id: int,
        limit: int,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve recent Lighter trades."""
        return await self._native_public("get_recent_trades", self._native_params(**locals()))

    async def get_trades(
        self,
        sort_by: str,
        limit: int,
        market_id: int | None = None,
        market_type: str | None = None,
        account_index: int | None = None,
        order_index: int | None = None,
        sort_dir: str | None = None,
        cursor: str | None = None,
        from_: int | None = None,
        ask_filter: int | None = None,
        role: str | None = None,
        type_: str | None = None,
        aggregate: bool | None = None,
        skip_ask_order_id: str | None = None,
        skip_bid_order_id: str | None = None,
        authorization: str | None = None,
        integrator_account_index: int | None = None,
        order_index_str: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve auth-gated Lighter trades.

        market_type is all or comma-separated perp, spot and bo; order_index_str is the
        string form of order_index and takes precedence over it.
        """
        return await self._native_public("get_trades", self._native_params(**locals()))

    async def get_binary_options_operator_markets(
        self,
        operator_account_index: int,
        cursor: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Get the binary options market slots an operator account runs (Lighter Core only).

        GET /api/v1/operatorMarkets, ascending by market_slot; pass next_cursor as cursor.
        limit is 1..200 (default 100). Source:
        https://docs.lighter.xyz/api/binary-options/operatormarkets

        """
        return await self._native_public(
            "get_binary_options_operator_markets", self._native_params(**locals())
        )

    async def get_aggregated_trades(
        self,
        account_index: int,
        market_id: int | None = None,
        market_type: list[str] | str | None = None,
        order_index_str: str | None = None,
        cursor: str | None = None,
        ask_filter: int | None = None,
        role: str | None = None,
        type_: str | None = None,
        start_timestamp: int | None = None,
        end_timestamp: int | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve an account's fills grouped by order (no auth token needed).

        GET /api/v1/aggregatedTrades. market_type is spot, perps or bo (several allowed);
        type_ is trade, liquidation, deleverage or market_settlement; role is maker or taker;
        ask_filter is -1, 0 or 1; start_timestamp (inclusive) and end_timestamp (exclusive) are
        ms on or after 1737072000000; limit is 1..1000. Source:
        https://docs.lighter.xyz/api/orders/aggregatedtrades

        """
        return await self._native_public(
            "get_aggregated_trades",
            self._native_params(
                account_index=account_index,
                market_id=market_id,
                market_type=market_type
                if market_type is None or isinstance(market_type, str)
                else ",".join(market_type),
                order_index_str=order_index_str,
                cursor=cursor,
                ask_filter=ask_filter,
                role=role,
                type_=type_,
                start_timestamp=start_timestamp,
                end_timestamp=end_timestamp,
                limit=limit,
            ),
        )

    async def get_candles(
        self,
        market_id: int,
        resolution: str,
        start_timestamp: int,
        end_timestamp: int,
        count_back: int,
        set_timestamp_to_end: bool | None = None,
        merge_mark_price: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter candlesticks; merge_mark_price merges mark-price samples in."""
        return await self._native_public("get_candles", self._native_params(**locals()))

    async def get_funding_rates(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter funding rates."""
        return await self._native_public("get_funding_rates", self._native_params(**locals()))

    async def get_mark_price_candles(
        self,
        market_id: int,
        resolution: str,
        start_timestamp: int,
        end_timestamp: int,
        count_back: int,
        connect_opens: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter mark-price candlesticks; connect_opens opens at the prior close."""
        return await self._native_public("get_mark_price_candles", self._native_params(**locals()))

    async def get_market_price_charts(
        self, market_ids: list[int] | None = None
    ) -> dict[str, Any] | list[Any]:
        """Retrieve hourly price charts for the last 24 hours."""
        return await self._native_public("get_market_price_charts", self._native_params(**locals()))

    async def get_synthetic_spot_info(self, symbol: str) -> dict[str, Any] | list[Any]:
        """Retrieve synthetic spot information for an equity symbol."""
        return await self._native_public("get_synthetic_spot_info", self._native_params(**locals()))

    async def get_fundings(
        self,
        market_id: int,
        resolution: str,
        start_timestamp: int,
        end_timestamp: int,
        count_back: int,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter historical fundings."""
        return await self._native_public("get_fundings", self._native_params(**locals()))

    async def get_exchange_stats(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter exchange statistics."""
        return await self._native_public("get_exchange_stats", self._native_params(**locals()))

    async def get_execute_stats(self, period: str) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter execution statistics."""
        return await self._native_public("get_execute_stats", self._native_params(**locals()))

    async def get_exchange_metrics(
        self,
        period: str,
        kind: str,
        filter: str | None = None,
        value: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter exchange metrics."""
        return await self._native_public("get_exchange_metrics", self._native_params(**locals()))

    async def get_deposit_networks(self) -> dict[str, Any] | list[Any]:
        """Retrieve supported Lighter deposit networks."""
        return await self._native_public("get_deposit_networks", self._native_params(**locals()))

    async def get_fastbridge_info(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter fast bridge information."""
        return await self._native_public("get_fastbridge_info", self._native_params(**locals()))

    async def get_layer1_basic_info(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter layer-1 basic information."""
        return await self._native_public("get_layer1_basic_info", self._native_params(**locals()))

    async def get_lease_options(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter account lease options."""
        return await self._native_public("get_lease_options", self._native_params(**locals()))

    async def get_account(
        self,
        by: str,
        value: str,
        active_only: bool | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve public Lighter account data."""
        return await self._native_public("get_account", self._native_params(**locals()))

    async def get_accounts_by_l1_address(
        self,
        l1_address: str,
        cursor: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter accounts tied to an L1 address."""
        return await self._native_public(
            "get_accounts_by_l1_address",
            self._native_params(**locals()),
        )

    async def get_account_metadata(
        self,
        by: str,
        value: str,
        cursor: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter account metadata."""
        return await self._native_public("get_account_metadata", self._native_params(**locals()))

    async def get_api_keys(
        self,
        account_index: int,
        api_key_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter API key metadata; auth for the account adds each key's restrictions."""
        return await self._native_public("get_api_keys", self._native_params(**locals()))

    async def get_price_oracle_info(self, symbol: str | None = None) -> dict[str, Any] | list[Any]:
        """Retrieve price oracle sources, median exchanges and price caps (one symbol or all)."""
        return await self._native_public("get_price_oracle_info", self._native_params(**locals()))

    async def get_binary_options_events(
        self,
        *,
        event_ids: list[int] | str | None = None,
        market_ids: list[int] | str | None = None,
        creator_account_index: int | None = None,
        cursor: int | None = None,
        active: bool | None = None,
        limit: int | None = None,
        tag: str | None = None,
        event_kind: str | None = None,
        start_from: int | None = None,
        start_before: int | None = None,
        sort: str | None = None,
        order: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Discover binary options events and their order books (Lighter only).

        event_ids and market_ids take up to 50 positive IDs each and are mutually exclusive;
        event_kind is one_off or recurrent, sort id or start_at, order asc or desc.
        """
        return await self._native_public(
            "get_binary_options_events",
            self._native_params(
                event_ids=_id_list(event_ids),
                market_ids=_id_list(market_ids),
                creator_account_index=creator_account_index,
                cursor=cursor,
                active=active,
                limit=limit,
                tag=tag,
                event_kind=event_kind,
                start_from=start_from,
                start_before=start_before,
                sort=sort,
                order=order,
            ),
        )

    async def get_fee_tiers(self, filter: str | None = None) -> dict[str, Any] | list[Any]:  # noqa: A002
        """Retrieve fee tiers; filter is all, bo (binary options and staking), perps or spot."""
        return await self._native_public("get_fee_tiers", self._native_params(**locals()))

    async def get_up_down_candles(
        self,
        symbol: str,
        duration: str,
        start_timestamp: int,
        end_timestamp: int,
        resolution: str | None = None,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve the underlying-price candles of an Up/Down series, oldest first (Lighter only).

        symbol and duration name the series (e.g. btc and 5m); resolution is 1s or 30s and
        one request covers at most 24 hours.
        """
        return await self._native_public("get_up_down_candles", self._native_params(**locals()))

    async def get_points_leaderboard(
        self,
        type_: str,
        l1_address: str | None = None,
        competition_id: str | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve the points leaderboard (weekly, all or competition; Robinhood Chain only)."""
        return await self._native_public("get_points_leaderboard", self._native_params(**locals()))

    async def get_partner_stats_v2(
        self,
        account_indexes: list[int] | int | str,
        start_timestamp: int | None = None,
        end_timestamp: int | None = None,
        period: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Retrieve partner statistics for up to 100 accounts: totals plus one entry per account.

        account_indexes is a list, one index or a comma-separated string. Without timestamps or
        period the stats cover all time; period (7d or 30d) cannot be combined with
        start_timestamp or end_timestamp, which are milliseconds.
        """
        return await self._native_public(
            "get_partner_stats_v2",
            self._native_params(
                account_indexes=_id_list(account_indexes),
                start_timestamp=start_timestamp,
                end_timestamp=end_timestamp,
                period=period,
            ),
        )

    async def get_public_pools_metadata(
        self,
        index: int,
        limit: int,
        filter: str | None = None,
        account_index: int | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter public pool metadata."""
        return await self._native_public(
            "get_public_pools_metadata",
            self._native_params(**locals()),
        )

    async def get_pnl(
        self,
        by: str,
        value: str,
        resolution: str,
        start_timestamp: int,
        end_timestamp: int,
        count_back: int,
        ignore_transfers: bool | None = None,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter PnL data."""
        return await self._native_public("get_pnl", self._native_params(**locals()))

    async def get_asset_details(self, asset_id: int | None = None) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter asset metadata."""
        return await self._native_public("get_asset_details", self._native_params(**locals()))

    async def get_system_config(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter system configuration."""
        return await self._native_public("get_system_config", self._native_params(**locals()))

    async def get_tokens(
        self,
        account_index: int,
        authorization: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter account tokens."""
        return await self._native_public("get_tokens", self._native_params(**locals()))

    async def get_token_list(self) -> dict[str, Any] | list[Any]:
        """Retrieve Lighter token list."""
        return await self._native_public("get_token_list", self._native_params(**locals()))

    async def get_transaction(self, *, by: str, value: str) -> dict[str, Any] | list[Any]:
        """

        GET /api/v1/tx.

        Source:
        https://github.com/elliottech/lighter-python/blob/main/lighter/api/transaction_api.py

        """
        return await self._native_public("get_transaction", self._native_params(by=by, value=value))

    async def get_transaction_by_l1_hash(self, *, hash: str) -> dict[str, Any] | list[Any]:
        """

        GET /api/v1/txFromL1TxHash.

        Source:
        https://github.com/elliottech/lighter-python/blob/main/lighter/api/transaction_api.py

        """
        return await self._native_public(
            "get_transaction_by_l1_hash", self._native_params(hash=hash)
        )

    async def create_deposit_intent_address(
        self, *, chain_id: str, from_addr: str, amount: str, is_external_deposit: bool | None = None
    ) -> dict[str, Any] | list[Any]:
        """
        POST /api/v1/createIntentAddress.

        Source: https://github.com/elliottech/lighter-python/blob/main/lighter/api/bridge_api.py
        """
        return await self._native_public(
            "create_deposit_intent_address",
            self._native_params(
                chain_id=chain_id,
                from_addr=from_addr,
                amount=amount,
                is_external_deposit=is_external_deposit,
            ),
        )

    async def get_latest_deposit(self, *, l1_address: str) -> dict[str, Any] | list[Any]:
        """
        GET /api/v1/deposit/latest.

        Source: https://github.com/elliottech/lighter-python/blob/main/lighter/api/bridge_api.py
        """
        return await self._native_public(
            "get_latest_deposit", self._native_params(l1_address=l1_address)
        )

    async def get_pnl_leaderboard(
        self,
        *,
        time_window: str | None = None,
        sort_by: str | None = None,
        sort_dir: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        search: str | None = None,
        l1_addresses: list[str] | str | None = None,
        integrator_account_index: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Query the official Lighter PnL leaderboard.

        Every filter is optional (the exchange defaults to all, pnl, desc, 10 and 0); sort_by
        also takes streak, and l1_addresses takes up to 150 addresses.
        """
        return await self._native_public(
            "get_pnl_leaderboard",
            self._native_params(
                **{
                    "time_window": time_window,
                    "sort_by": sort_by,
                    "sort_dir": sort_dir,
                    "limit": limit,
                    "offset": offset,
                    "search": search,
                    "l1_addresses": l1_addresses
                    if l1_addresses is None or isinstance(l1_addresses, str)
                    else ",".join(l1_addresses),
                    "integrator_account_index": integrator_account_index,
                }
            ),
        )

    async def get_explorer_account_logs(
        self,
        *,
        param: str,
        limit: int | None = None,
        offset: int | str | None = None,
        pub_data_type: list[str] | None = None,
    ) -> dict[str, Any] | list[Any]:
        """Query an account's explorer logs; limit (up to 100) and offset default to 100 and 0."""
        return await self._native_public(
            "get_explorer_account_logs",
            self._native_params(
                **{
                    "param": param,
                    "pub_data_type": json.dumps(pub_data_type)
                    if pub_data_type is not None
                    else None,
                    "limit": limit,
                    "offset": offset,
                }
            ),
        )

    async def get_explorer_account_positions(self, *, param: str) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public(
            "get_explorer_account_positions", self._native_params(**{"param": param})
        )

    async def get_explorer_account_assets(self, *, param: str) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public(
            "get_explorer_account_assets", self._native_params(**{"param": param})
        )

    async def get_explorer_blocks(self) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public("get_explorer_blocks", self._native_params(**{}))

    async def get_explorer_block(self, *, block_id: int) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public(
            "get_explorer_block", self._native_params(**{"blockId": block_id})
        )

    async def get_explorer_log(self, *, hash: str) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public("get_explorer_log", self._native_params(**{"hash": hash}))

    async def get_explorer_markets(self) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public("get_explorer_markets", self._native_params(**{}))

    async def get_explorer_market_logs(
        self, *, symbol: str, limit: int | None = None, offset: str | None = None
    ) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public(
            "get_explorer_market_logs",
            self._native_params(**{"symbol": symbol, "limit": limit, "offset": offset}),
        )

    async def search_explorer(self, *, q: str) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public("search_explorer", self._native_params(**{"q": q}))

    async def get_explorer_transaction_stats(
        self, *, aggregation_period: str
    ) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public(
            "get_explorer_transaction_stats",
            self._native_params(**{"aggregation_period": aggregation_period}),
        )

    async def get_explorer_total(self) -> dict[str, Any] | list[Any]:
        """Query the official Lighter explorer API."""
        return await self._native_public("get_explorer_total", self._native_params(**{}))

    async def get_guilds(
        self,
        *,
        limit: int | None = None,
        offset: int | None = None,
        search: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        List active guilds, optionally filtered by a search string.

        GET /api/v1/guild/list; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/guild-discovery/guildlist
        """
        return await self._native_public("get_guilds", self._native_params(**locals()))

    async def get_guild_leaderboard(
        self,
        *,
        time_window: str | None = None,
        guild_id: int | None = None,
        search: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Rank guilds over time_window (24h, 7d, 30d or all; the server defaults to 30d).

        GET /api/v1/guild/leaderboard; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/guild-discovery/guildleaderboard
        """
        return await self._native_public("get_guild_leaderboard", self._native_params(**locals()))

    async def get_guild(
        self,
        *,
        guild_id: int,
        include_positions: bool | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        Look up one guild's members and 30-day stats, with open positions on request.

        GET /api/v1/guild; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/guild-discovery/guild
        """
        return await self._native_public("get_guild", self._native_params(**locals()))

    async def get_guild_by_referral_code(
        self,
        *,
        code: str,
    ) -> dict[str, Any] | list[Any]:
        """
        Look up the guild of a referral code's owner.

        GET /api/v1/guild/byReferralCode; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/guild-discovery/guildbyreferralcode
        """
        return await self._native_public(
            "get_guild_by_referral_code", self._native_params(**locals())
        )

    async def get_guild_duel_metrics(self) -> dict[str, Any] | list[Any]:
        """
        List the scoring metrics a challenge can use.

        GET /api/v1/guild/duel/metrics; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duels/guildduelmetrics
        """
        return await self._native_public("get_guild_duel_metrics", [])

    async def get_guild_duel(
        self,
        *,
        duel_id: int,
    ) -> dict[str, Any] | list[Any]:
        """
        Get a duel in any status, with its offer history.

        GET /api/v1/guild/duel; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duels/guildduel
        """
        return await self._native_public("get_guild_duel", self._native_params(**locals()))

    async def get_guild_duels(
        self,
        *,
        guild_id: int | None = None,
        status: str | None = None,
        limit: int | None = None,
        cursor: str | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        List duels by status: open, upcoming, live, finished or all.

        GET /api/v1/guild/duel/list; not available on Robinhood Chain.
        https://docs.lighter.xyz/api/guilds/duels/guildduellist
        """
        return await self._native_public("get_guild_duels", self._native_params(**locals()))


def _id_list(ids: list[int] | int | str | None) -> str | None:
    """Join IDs as the comma-separated list the events and partner stats endpoints take."""
    if ids is None or isinstance(ids, str):
        return ids
    if isinstance(ids, int):
        return str(ids)
    return ",".join(str(value) for value in ids)
