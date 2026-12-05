"""OKX public HTTP client backed by Rust."""

from typing import Any

from dcex._input_codec import normalize_params

from .._native_http import request_native_json
from ..utils.errors import FailedRequestError
from ..utils.helpers import generate_timestamp
from ._http_manager import HTTPManager


class PublicHTTP(HTTPManager):
    """HTTP client for OKX public data operations."""

    def _native_public(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> Any:  # noqa: ANN401
        """Call a Rust-backed OKX public method and decode its JSON body."""
        if self._native_client is None:
            raise RuntimeError("OKX native client is required for public methods.")
        try:
            response, data = request_native_json(
                self._native_client,
                "public_request",
                method_name,
                params,
            )
        except RuntimeError as exc:
            status_code, resp_headers = self._exception_response_details(exc)
            raise FailedRequestError(
                request=f"OKX {method_name} | Params: {params}",
                message=str(exc),
                status_code=status_code,
                time=str(generate_timestamp(iso_format=True)),
                resp_headers=resp_headers,
                response_data=getattr(exc, "response_data", None),
            ) from exc
        self._store_response_headers(response)
        return data

    @staticmethod
    def _params(**kwargs: object) -> list[tuple[str, str]]:
        """Convert optional Python arguments into native string pairs."""
        kwargs = normalize_params(kwargs)
        params: list[tuple[str, str]] = []
        for key, value in kwargs.items():
            if value is None:
                continue
            params.append((key, str(value)))
        return params

    def get_public_instruments(
        self,
        instType: str,
        seriesId: str | None = None,
        instFamily: str | None = None,
        product_symbol: str | None = None,
    ) -> dict[str, Any]:
        """Get public instrument information."""
        inst_id = product_symbol if product_symbol is not None else None
        return self._native_public(
            "get_public_instruments",
            self._params(
                instType=instType,
                seriesId=seriesId,
                instFamily=instFamily,
                instId=inst_id,
            ),
        )

    def get_public_underlying(self, instType: str) -> dict[str, Any]:
        """Get available futures or options instrument families."""
        return self._native_public("get_public_underlying", self._params(instType=instType))

    def get_funding_rate(self, product_symbol: str) -> dict[str, Any]:
        """Get current funding rate for a trading pair."""
        return self._native_public(
            "get_funding_rate",
            self._params(instId=product_symbol),
        )

    def get_funding_rate_history(
        self,
        product_symbol: str,
        before: str | None = None,
        after: str | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get historical funding rates for a trading pair."""
        return self._native_public(
            "get_funding_rate_history",
            self._params(
                instId=product_symbol,
                before=before,
                after=after,
                limit=limit,
            ),
        )

    def get_open_interest(
        self,
        instType: str = "SWAP",
        instFamily: str | None = None,
        product_symbol: str | None = None,
    ) -> dict[str, Any]:
        """Get public open interest data."""
        inst_id = product_symbol if product_symbol is not None else None
        return self._native_public(
            "get_open_interest",
            self._params(instType=instType, instFamily=instFamily, instId=inst_id),
        )

    def get_position_tiers(
        self,
        instType: str = "SWAP",
        tdMode: str = "isolated",
        instFamily: str | None = None,
        product_symbol: str | None = None,
        ccy: str | None = None,
        tier: str | None = None,
    ) -> dict[str, Any]:
        """Get position tiers information."""
        inst_id = product_symbol if product_symbol is not None else None
        if (
            inst_id is not None
            and instFamily is None
            and instType.upper() in {"SWAP", "FUTURES", "OPTION"}
        ):
            symbol_parts = inst_id.split("-")
            if len(symbol_parts) >= 2:
                instFamily = "-".join(symbol_parts[:2])
        return self._native_public(
            "get_position_tiers",
            self._params(
                instType=instType,
                tdMode=tdMode,
                instFamily=instFamily,
                instId=inst_id,
                ccy=ccy,
                tier=tier,
            ),
        )

    def get_trading_data_support_coin(self) -> dict[str, Any]:
        """Get currencies supported by OKX trading data endpoints."""
        return self._native_public("get_trading_data_support_coin", [])

    def get_taker_volume(
        self,
        ccy: str,
        instType: str = "SPOT",
        begin: int | None = None,
        end: int | None = None,
        period: str = "5m",
    ) -> dict[str, Any]:
        """Get taker volume by currency and instrument type."""
        return self._native_public(
            "get_taker_volume",
            self._params(ccy=ccy, instType=instType, begin=begin, end=end, period=period),
        )

    def get_contract_taker_volume(
        self,
        product_symbol: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
        unit: str | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get contract taker volume history."""
        return self._native_public(
            "get_contract_taker_volume",
            self._params(
                instId=product_symbol,
                period=period,
                begin=begin,
                end=end,
                unit=unit,
                limit=limit,
            ),
        )

    def get_long_short_ratio(
        self,
        ccy: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
    ) -> dict[str, Any]:
        """Get long and short account ratio by currency."""
        return self._native_public(
            "get_long_short_ratio",
            self._params(ccy=ccy, period=period, begin=begin, end=end),
        )

    def get_contract_long_short_ratio(
        self,
        product_symbol: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get contract long and short account ratio."""
        return self._native_public(
            "get_contract_long_short_ratio",
            self._params(
                instId=product_symbol,
                period=period,
                begin=begin,
                end=end,
                limit=limit,
            ),
        )

    def get_top_trader_long_short_account_ratio(
        self,
        product_symbol: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get top trader contract long and short account ratio."""
        return self._native_public(
            "get_top_trader_long_short_account_ratio",
            self._params(
                instId=product_symbol,
                period=period,
                begin=begin,
                end=end,
                limit=limit,
            ),
        )

    def get_top_trader_long_short_position_ratio(
        self,
        product_symbol: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get top trader contract long and short position ratio."""
        return self._native_public(
            "get_top_trader_long_short_position_ratio",
            self._params(
                instId=product_symbol,
                period=period,
                begin=begin,
                end=end,
                limit=limit,
            ),
        )

    def get_contracts_open_interest_and_volume(
        self,
        ccy: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
    ) -> dict[str, Any]:
        """Get contracts open interest and volume by currency."""
        return self._native_public(
            "get_contracts_open_interest_and_volume",
            self._params(ccy=ccy, period=period, begin=begin, end=end),
        )

    def get_contract_open_interest_history(
        self,
        product_symbol: str,
        period: str = "5m",
        begin: int | None = None,
        end: int | None = None,
        limit: str | None = None,
    ) -> dict[str, Any]:
        """Get contract open interest history."""
        return self._native_public(
            "get_contract_open_interest_history",
            self._params(
                instId=product_symbol,
                period=period,
                begin=begin,
                end=end,
                limit=limit,
            ),
        )

    def get_delivery_exercise_history(
        self,
        instType: str = "OPTION",
        *,
        uly: str | None = None,
        instFamily: str | None = None,
        after: str | None = None,
        before: str | None = None,
        limit: int | None = None,
    ) -> dict[str, Any]:
        """Get futures delivery or option exercise history."""
        return self._native_public(
            "get_delivery_exercise_history",
            self._params(
                instType=instType,
                uly=uly,
                instFamily=instFamily,
                after=after,
                before=before,
                limit=limit,
            ),
        )

    def get_option_summary(
        self,
        *,
        uly: str | None = None,
        expTime: str | None = None,
        instFamily: str | None = None,
    ) -> dict[str, Any]:
        """Get option market data including Greeks and implied volatility."""
        return self._native_public(
            "get_option_summary",
            self._params(uly=uly, expTime=expTime, instFamily=instFamily),
        )

    def get_option_tick_bands(
        self, instType: str = "OPTION", *, instFamily: str | None = None
    ) -> dict[str, Any]:
        """Get option instrument tick bands."""
        return self._native_public(
            "get_option_tick_bands",
            self._params(instType=instType, instFamily=instFamily),
        )

    def get_option_trades(
        self,
        *,
        instId: str | None = None,
        instFamily: str | None = None,
        optType: str | None = None,
    ) -> dict[str, Any]:
        """Get recent public option trades."""
        return self._native_public(
            "get_option_trades",
            self._params(instId=instId, instFamily=instFamily, optType=optType),
        )

    def get_options_open_interest_and_volume(self, ccy: str, period: str = "8H") -> dict[str, Any]:
        """Get aggregate option open interest and volume."""
        return self._native_public(
            "get_options_open_interest_and_volume",
            self._params(ccy=ccy, period=period),
        )

    def get_option_put_call_ratio(self, ccy: str, period: str = "8H") -> dict[str, Any]:
        """Get option put/call open-interest and volume ratios."""
        return self._native_public(
            "get_option_put_call_ratio", self._params(ccy=ccy, period=period)
        )

    def get_option_open_interest_and_volume_by_expiry(
        self, ccy: str, period: str = "8H"
    ) -> dict[str, Any]:
        """Get option open interest and volume grouped by expiry."""
        return self._native_public(
            "get_option_open_interest_and_volume_by_expiry",
            self._params(ccy=ccy, period=period),
        )

    def get_option_open_interest_and_volume_by_strike(
        self, ccy: str, expTime: str, *, period: str = "8H"
    ) -> dict[str, Any]:
        """Get option open interest and volume grouped by strike."""
        return self._native_public(
            "get_option_open_interest_and_volume_by_strike",
            self._params(ccy=ccy, expTime=expTime, period=period),
        )

    def get_option_taker_block_volume(self, ccy: str, period: str = "8H") -> dict[str, Any]:
        """Get option taker and block-trade buy/sell volume."""
        return self._native_public(
            "get_option_taker_block_volume", self._params(ccy=ccy, period=period)
        )

    def get_mm_instrument_types(
        self,
        *,
        inst_type: str | None = None,
        inst_id: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v5/public/mm-instrument-types.

        Source: https://www.okx.com/docs-v5/en/#public-data-rest-api-get-mm-instrument-types
        """
        return self._native_public(
            "get_mm_instrument_types",
            self._native_params(**{"instType": inst_type, "instId": inst_id}),
        )

    def get_corporate_actions(
        self,
        *,
        ticker: str | None = None,
        inst_id: str | None = None,
        limit: str | None = None,
        after: str | None = None,
        before: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v5/public/corporate-actions.

        Corporate action events (dividends, splits, spinoffs) of the stocks underlying
        stock-backed instruments. ``ticker`` and ``inst_id`` are mutually exclusive;
        ``after``/``before`` page by ``caEventId``.
        Source: https://www.okx.com/docs-v5/en/#public-data-rest-api-get-corporate-actions
        """
        return self._native_public(
            "get_corporate_actions",
            self._native_params(
                **{
                    "ticker": ticker,
                    "instId": inst_id,
                    "limit": limit,
                    "after": after,
                    "before": before,
                }
            ),
        )
