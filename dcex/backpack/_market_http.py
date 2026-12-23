"""Backpack public market-data HTTP client."""

import base64
import json
from collections.abc import Mapping
from typing import Any

from ._http_manager import HTTPManager


class MarketHTTP(HTTPManager):
    """HTTP client for Backpack public REST APIs."""

    def get_assets(self, country: str | None = None) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack asset metadata."""
        return self._native_public("get_assets", self._native_params(country=country))

    def get_collateral(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack public collateral parameters."""
        return self._native_public("get_collateral", [])

    def get_borrow_lend_markets(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend markets."""
        return self._native_public("get_borrow_lend_markets", [])

    def get_borrow_lend_market_history(
        self,
        interval: str,
        symbol: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend market history."""
        return self._native_public(
            "get_borrow_lend_market_history",
            self._native_params(interval=interval, symbol=symbol),
        )

    def get_borrow_lend_apy(self, tierId: int | None = None) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack borrow/lend APY rates."""
        return self._native_public("get_borrow_lend_apy", self._native_params(tierId=tierId))

    def get_borrow_lend_liquidation_price(
        self,
        borrow: Mapping[str, Any],
        subaccountId: int | None = None,  # noqa: N803
    ) -> dict[str, Any] | list[Any] | str:
        """Estimate liquidation price for a proposed borrow/lend position."""
        encoded = base64.b64encode(
            json.dumps(dict(borrow), separators=(",", ":")).encode("utf-8")
        ).decode("ascii")
        return self._native_public(
            "get_borrow_lend_liquidation_price",
            self._native_params(borrow=encoded, subaccountId=subaccountId),
        )

    def get_markets(
        self,
        marketType: list[str] | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack markets."""
        return self._native_public("get_markets", self._native_params(marketType=marketType))

    def get_market(self, product_symbol: str) -> dict[str, Any] | list[Any] | str:
        """Retrieve one Backpack market."""
        return self._native_public(
            "get_market",
            self._native_params(product_symbol=product_symbol),
        )

    def get_order_book_depth(
        self,
        product_symbol: str,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack order book depth."""
        return self._native_public(
            "get_order_book_depth",
            self._native_params(product_symbol=product_symbol, limit=limit),
        )

    def get_market_sessions(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack market sessions."""
        return self._native_public("get_market_sessions", [])

    def get_market_holidays(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack market closures and shortened trading days."""
        return self._native_public("get_market_holidays", [])

    def get_stock_corporate_action_schedule(
        self, symbol: str | None = None
    ) -> dict[str, Any] | list[Any] | str:
        """
        Stock splits and dividends from 45 days ago to 90 days ahead, with Backpack's steps.

        ``symbol`` is an optional stock ticker such as ``AAPL`` or ``AAPL.US``.
        Source: https://docs.backpack.exchange/#tag/Stocks/operation/get_stock_corporate_action_schedule
        """
        return self._native_public(
            "get_stock_corporate_action_schedule", self._native_params(symbol=symbol)
        )

    def get_stock_indicative_quote(
        self, symbol: str, side: str, quantity: str
    ) -> dict[str, Any] | list[Any] | str:
        """
        Indicative RFQ quote for a stock ticker such as ``AAPL`` or ``AAPL.US``.

        ``side`` is ``Bid`` or ``Ask`` as the requester sees it.
        Source: https://docs.backpack.exchange/#tag/Markets/operation/get_stock_indicative_quote
        """
        return self._native_public(
            "get_stock_indicative_quote",
            self._native_params(symbol=symbol, side=side, quantity=quantity),
        )

    def get_securities(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack securities."""
        return self._native_public("get_securities", [])

    def get_rfq_constraints(
        self,
        product_symbol: str,
        session_name: str,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve exact RFQ quantity constraints for one security session."""
        return self._native_public(
            "get_rfq_constraints",
            self._native_params(product_symbol=product_symbol, sessionName=session_name),
        )

    def get_mark_prices(
        self,
        product_symbol: str | None = None,
        marketType: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack mark prices."""
        return self._native_public(
            "get_mark_prices",
            self._native_params(product_symbol=product_symbol, marketType=marketType),
        )

    def get_open_interest(
        self,
        product_symbol: str | None = None,
        marketType: list[str] | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """
        Retrieve Backpack open interest.

        Without ``product_symbol``, ``marketType`` picks the market types listed (Backpack
        returns spot and perp by default).
        """
        return self._native_public(
            "get_open_interest",
            self._native_params(product_symbol=product_symbol, marketType=marketType),
        )

    def get_funding_rates(
        self,
        product_symbol: str,
        limit: int | None = None,
        offset: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack historical funding rates."""
        return self._native_public(
            "get_funding_rates",
            self._native_params(product_symbol=product_symbol, limit=limit, offset=offset),
        )

    def get_klines(
        self,
        product_symbol: str,
        interval: str,
        startTime: int,
        endTime: int | None = None,
        priceType: str | None = None,
        source: str | None = None,
        fill: bool | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack candlesticks; fill applies only to source="External"."""
        return self._native_public(
            "get_klines",
            self._native_params(
                product_symbol=product_symbol,
                interval=interval,
                startTime=startTime,
                endTime=endTime,
                priceType=priceType,
                source=source,
                fill=fill,
            ),
        )

    def get_ticker(
        self,
        product_symbol: str,
        interval: str | None = None,
        source: str | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve one Backpack ticker."""
        return self._native_public(
            "get_ticker",
            self._native_params(
                product_symbol=product_symbol,
                interval=interval,
                source=source,
            ),
        )

    def get_tickers(
        self,
        interval: str | None = None,
        source: str | None = None,
        marketType: list[str] | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack tickers of the given market types (default: spot and perp)."""
        return self._native_public(
            "get_tickers",
            self._native_params(interval=interval, source=source, marketType=marketType),
        )

    def get_status(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack system status."""
        return self._native_public("get_status", [])

    def ping(self) -> dict[str, Any] | list[Any] | str:
        """Ping Backpack REST API."""
        return self._native_public("ping", [])

    def get_time(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack system time."""
        return self._native_public("get_time", [])

    def get_wallets(self) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack public wallet addresses."""
        return self._native_public("get_wallets", [])

    def get_recent_trades(
        self,
        product_symbol: str,
        limit: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack recent public trades."""
        return self._native_public(
            "get_recent_trades",
            self._native_params(product_symbol=product_symbol, limit=limit),
        )

    def get_historical_trades(
        self,
        product_symbol: str,
        limit: int | None = None,
        offset: int | None = None,
    ) -> dict[str, Any] | list[Any] | str:
        """Retrieve Backpack historical public trades."""
        return self._native_public(
            "get_historical_trades",
            self._native_params(product_symbol=product_symbol, limit=limit, offset=offset),
        )

    def get_vaults(self) -> Any:  # noqa: ANN401
        """GET /api/v1/vaults. Native asset symbols; vault operator permissions may apply."""
        return self._native_public("get_vaults", self._native_params())

    def get_vault_history(self, *, interval: str, vault_id: int | None = None) -> Any:  # noqa: ANN401
        """
        GET /api/v1/vaults/history. Native asset symbols; vault operator permissions may apply.
        """
        return self._native_public(
            "get_vault_history", self._native_params(interval=interval, vaultId=vault_id)
        )
