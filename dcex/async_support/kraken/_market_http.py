"""Kraken public market-data async HTTP client backed by Rust."""

from json import dumps
from typing import Any

from ..._native_http import request_native_json_async
from ...utils.errors import FailedRequestError
from ...utils.helpers import generate_timestamp
from ._http_manager import HTTPManager


class MarketHTTP(HTTPManager):
    """Async HTTP client for Kraken public market-data APIs."""

    async def _native_public(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> Any:  # noqa: ANN401
        """Call a Rust-backed Kraken public method and decode its JSON body."""
        if self._native_client is None:
            raise RuntimeError("Kraken native client is required for public market methods.")
        try:
            response, data = await request_native_json_async(
                self._native_client,
                "public_request",
                method_name,
                params,
            )
        except RuntimeError as exc:
            status_code, resp_headers = self._exception_response_details(exc)
            raise FailedRequestError(
                request=f"KRAKEN {method_name} | Params: {params}",
                message=str(exc),
                status_code=status_code,
                time=str(generate_timestamp(iso_format=True)),
                resp_headers=resp_headers,
                response_data=getattr(exc, "response_data", None),
            ) from exc
        self._store_response_headers(response)
        return data

    async def get_server_time(self) -> dict[str, Any]:
        """Retrieve Kraken spot server time."""
        return await self._native_public("get_server_time", [])

    async def get_spot_system_status(self) -> dict[str, Any]:
        """Retrieve Kraken spot system status."""
        return await self._native_public("get_spot_system_status", [])

    async def get_custody_assets(self) -> list[dict[str, Any]]:
        """
        GET /v0/insto/custody/assets.

        Custody assets that accept deposits or spot-to-vault transfers, with their supported
        actions; withdraw-only assets are left out. No authentication is required.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-assets
        """
        return await self._native_public("get_custody_assets", [])

    async def get_instrument_definitions(
        self,
        cursor: str | None = None,
        limit: int | None = None,
        instrument_ids: list[str] | None = None,
    ) -> dict[str, Any]:
        """
        Retrieve one page of instrument reference data (Kraken US Perps for now).

        Request the first page without cursor, then pass result["cursor"]["next"] until the
        response has no cursor. limit is 1..1000 (default 500); instrument_ids takes up to
        1,000 numeric id strings and should be repeated on every page.
        """
        return await self._native_public(
            "get_instrument_definitions",
            self._native_params(cursor=cursor, limit=limit, instrument_ids=instrument_ids),
        )

    async def get_spot_assets(
        self,
        asset: str | None = None,
        aclass: str | None = None,
        assetVersion: int | None = None,
        include_spv: bool | None = None,
    ) -> dict[str, Any]:
        """
        Retrieve Kraken spot asset metadata.

        include_spv=False leaves out the SPV entries of tokenized assets (full listings only).
        """
        return await self._native_public(
            "get_spot_assets",
            self._native_params(
                asset=asset, aclass=aclass, assetVersion=assetVersion, include_spv=include_spv
            ),
        )

    async def get_spot_spread(
        self,
        product_symbol: str,
        since: str | None = None,
        assetVersion: int | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve recent Kraken spot bid/ask spreads."""
        return await self._native_public(
            "get_spot_spread",
            self._native_params(
                product_symbol=product_symbol,
                since=since,
                assetVersion=assetVersion,
                asset_class=asset_class,
            ),
        )

    async def get_spot_asset_pairs(
        self,
        pair: str | None = None,
        info: str = "info",
        assetVersion: int | None = None,
        aclass_base: str | None = None,
        country_code: str | None = None,
        execution_venue: str | None = None,
        include_spv: bool | None = None,
    ) -> dict[str, Any]:
        """
        Retrieve Kraken spot tradable asset pairs.

        include_spv=False leaves out the SPV pairs of tokenized assets (full listings only).
        """
        return await self._native_public(
            "get_spot_asset_pairs",
            self._native_params(
                pair=pair,
                info=info,
                assetVersion=assetVersion,
                aclass_base=aclass_base,
                country_code=country_code,
                execution_venue=execution_venue,
                include_spv=include_spv,
            ),
        )

    async def get_spot_ticker(
        self,
        product_symbol: str | None = None,
        pair: str | None = None,
        assetVersion: int | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot ticker data for one pair or all pairs."""
        if product_symbol is not None and pair is not None:
            raise ValueError("Specify either product_symbol or pair, not both.")
        return await self._native_public(
            "get_spot_ticker",
            self._native_params(
                product_symbol=product_symbol,
                pair=pair,
                assetVersion=assetVersion,
                asset_class=asset_class,
            ),
        )

    async def get_spot_orderbook(
        self,
        product_symbol: str,
        count: int | None = None,
        assetVersion: int | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot orderbook data."""
        return await self._native_public(
            "get_spot_orderbook",
            self._native_params(
                product_symbol=product_symbol,
                count=count,
                assetVersion=assetVersion,
                asset_class=asset_class,
            ),
        )

    async def get_spot_public_trades(
        self,
        product_symbol: str,
        since: str | None = None,
        count: int | None = None,
        assetVersion: int | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot public trades."""
        return await self._native_public(
            "get_spot_public_trades",
            self._native_params(
                product_symbol=product_symbol,
                since=since,
                count=count,
                assetVersion=assetVersion,
                asset_class=asset_class,
            ),
        )

    async def get_spot_kline(
        self,
        product_symbol: str,
        interval: int = 1,
        since: int | None = None,
        assetVersion: int | None = None,
        asset_class: str | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken spot OHLC candles."""
        return await self._native_public(
            "get_spot_kline",
            self._native_params(
                product_symbol=product_symbol,
                interval=interval,
                since=since,
                assetVersion=assetVersion,
                asset_class=asset_class,
            ),
        )

    async def get_futures_instruments(
        self,
        contractType: str | list[str] | None = None,
        expired: bool | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures instruments."""
        return await self._native_public(
            "get_futures_instruments",
            self._native_params(contractType=contractType, expired=expired),
        )

    async def get_futures_tickers(
        self,
        product_symbol: str | None = None,
        contractType: str | list[str] | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures ticker data for one symbol or all symbols."""
        return await self._native_public(
            "get_futures_tickers",
            self._native_params(product_symbol=product_symbol, contractType=contractType),
        )

    async def get_futures_orderbook(
        self,
        product_symbol: str,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures orderbook data."""
        return await self._native_public(
            "get_futures_orderbook",
            self._native_params(product_symbol=product_symbol),
        )

    async def get_futures_public_trades(
        self,
        product_symbol: str,
        lastTime: str | None = None,
        *,
        include_mtf_data: bool | None = None,
    ) -> dict[str, Any]:
        """
        Retrieve Kraken Futures recent public trade history.

        ``include_mtf_data`` maps to ``includeMTFData`` (Kraken's default is true).
        """
        return await self._native_public(
            "get_futures_public_trades",
            self._native_params(
                product_symbol=product_symbol, lastTime=lastTime, includeMTFData=include_mtf_data
            ),
        )

    async def get_futures_kline(
        self,
        product_symbol: str,
        timeframe: str,
        tick_type: str = "trade",
        from_: int | None = None,
        to: int | None = None,
        count: int | None = None,
    ) -> dict[str, Any]:
        """Retrieve Kraken Futures chart candles."""
        return await self._native_public(
            "get_futures_kline",
            self._native_params(
                product_symbol=product_symbol,
                timeframe=timeframe,
                tick_type=tick_type,
                from_=from_,
                to=to,
                count=count,
            ),
        )

    async def get_futures_funding_history(self, product_symbol: str) -> dict[str, Any]:
        """Get historical derivatives funding rates."""
        return await self._native_public(
            "get_futures_funding_history", self._native_params(product_symbol=product_symbol)
        )

    async def get_futures_instrument_status(self, *, product_symbol: str) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/instruments/{symbol}/status.

        Source: https://docs.kraken.com/api-reference/instrument-details/get-instrument-status
        """
        return await self._native_public(
            "get_futures_instrument_status", self._native_params(product_symbol=product_symbol)
        )

    async def get_futures_instrument_statuses(
        self, *, contract_types: list[str] | None = None
    ) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/instruments/status.

        Source: https://docs.kraken.com/api-reference/instrument-details/get-instrument-status-list
        """
        return await self._native_public(
            "get_futures_instrument_statuses",
            self._native_params(
                contractType=dumps(contract_types) if contract_types is not None else None
            ),
        )

    async def get_spot_grouped_orderbook(
        self, *, product_symbol: str, depth: int | None = None, grouping: int | None = None
    ) -> dict[str, Any]:
        """
        GET /0/public/GroupedBook.

        Source: https://docs.kraken.com/api-reference/market-data/get-grouped-order-book
        """
        return await self._native_public(
            "get_spot_grouped_orderbook",
            self._native_params(product_symbol=product_symbol, depth=depth, grouping=grouping),
        )

    async def get_spot_maintenance_schedule(self) -> dict[str, Any]:
        """
        GET /0/public/MaintenanceSchedule.

        Source: https://docs.kraken.com/api-reference/market-data/get-maintenance-schedule
        """
        return await self._native_public("get_spot_maintenance_schedule", self._native_params())

    async def get_futures_market_analytics(
        self, *, symbol: str, analytics_type: str, since: int, interval: int, to: int | None = None
    ) -> dict[str, Any]:
        """
        GET /api/charts/v1/analytics/{symbol}/{analytics_type}.

        Source: https://docs.kraken.com/api-reference/analytics/market-analytics
        """
        return await self._native_public(
            "get_futures_market_analytics",
            self._native_params(
                symbol=symbol, analytics_type=analytics_type, since=since, interval=interval, to=to
            ),
        )

    async def get_futures_ticker(self, *, symbol: str) -> dict[str, Any]:
        """
        GET /derivatives/api/v3/tickers/{symbol}.

        Source: https://docs.kraken.com/api-reference/market-data/get-ticker-by-symbol
        """
        return await self._native_public("get_futures_ticker", self._native_params(symbol=symbol))

    async def get_spot_post_trade_data(
        self,
        *,
        symbol: str | None = None,
        from_ts: str | None = None,
        to_ts: str | None = None,
        count: int | None = None,
    ) -> dict[str, Any]:
        """
        GET /0/public/PostTrade.

        Source: https://docs.kraken.com/api-reference/transparency/post-trade-data
        """
        return await self._native_public(
            "get_spot_post_trade_data",
            self._native_params(symbol=symbol, from_ts=from_ts, to_ts=to_ts, count=count),
        )

    async def get_spot_pre_trade_data(self, *, symbol: str) -> dict[str, Any]:
        """
        GET /0/public/PreTrade.

        Source: https://docs.kraken.com/api-reference/transparency/pre-trade-data
        """
        return await self._native_public(
            "get_spot_pre_trade_data", self._native_params(symbol=symbol)
        )

    async def get_futures_chart_types(self) -> dict[str, Any] | list[Any]:
        """
        GET /api/charts/v1/; public discovery/history; preserve response headers for pagination.
        """
        return await self._native_public("get_futures_chart_types", self._native_params())

    async def get_futures_chart_markets(self, *, tick_type: str) -> dict[str, Any] | list[Any]:
        """
        GET /api/charts/v1/{tick_type}; public discovery/history; preserve response headers for
        pagination.
        """
        return await self._native_public(
            "get_futures_chart_markets", self._native_params(tick_type=tick_type)
        )

    async def get_futures_chart_resolutions(
        self, *, tick_type: str, symbol: str
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/charts/v1/{tick_type}/{symbol}; public discovery/history; preserve response
        headers for pagination.
        """
        return await self._native_public(
            "get_futures_chart_resolutions", self._native_params(tick_type=tick_type, symbol=symbol)
        )

    async def get_futures_market_executions(
        self,
        *,
        tradeable: str,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/history/v3/market/{tradeable}/executions; public discovery/history; preserve
        response headers for pagination.
        """
        return await self._native_public(
            "get_futures_market_executions",
            self._native_params(
                tradeable=tradeable,
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
            ),
        )

    async def get_futures_market_orders(
        self,
        *,
        tradeable: str,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/history/v3/market/{tradeable}/orders; public discovery/history; preserve response
        headers for pagination.
        """
        return await self._native_public(
            "get_futures_market_orders",
            self._native_params(
                tradeable=tradeable,
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
            ),
        )

    async def get_futures_market_price(
        self,
        *,
        tradeable: str,
        since: int | None = None,
        before: int | None = None,
        sort: str | None = None,
        continuation_token: str | None = None,
        count: int | None = None,
    ) -> dict[str, Any] | list[Any]:
        """
        GET /api/history/v3/market/{tradeable}/price; public discovery/history; preserve response
        headers for pagination.
        """
        return await self._native_public(
            "get_futures_market_price",
            self._native_params(
                tradeable=tradeable,
                since=since,
                before=before,
                sort=sort,
                continuation_token=continuation_token,
                count=count,
            ),
        )

    async def get_futures_liquidity_pool_statistics(
        self, *, since: int, interval: int, to: int | None = None
    ) -> dict[str, Any]:
        """Retrieve public liquidity-pool statistics; time filters are epoch seconds."""
        return await self._native_public(
            "get_futures_liquidity_pool_statistics",
            self._native_params(since=since, interval=interval, to=to),
        )
