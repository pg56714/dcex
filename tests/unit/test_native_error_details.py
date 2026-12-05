"""A native request error keeps its HTTP status, response headers and item results."""

from __future__ import annotations

import importlib
import inspect
from typing import Any

import pytest

from dcex.utils.errors import FailedRequestError


class _RateLimited(RuntimeError):
    """The error the native client raises, with the attributes it attaches."""

    status_code = 429
    resp_headers = [("retry-after", "3")]
    response_data = [{"ordId": "1", "sCode": "0"}]


def _fail(*_args: object) -> None:
    raise _RateLimited("Exchange API Error: [HTTP 429] Too many requests (HTTP 429)")


async def _fail_async(*_args: object) -> None:
    _fail()


class _FailingNative:
    """Every native request method fails with a rate limit."""

    def __getattr__(self, name: str) -> Any:  # noqa: ANN401
        if name.endswith("_json_async"):
            return _fail_async
        if name.endswith("_json"):
            return _fail
        raise AttributeError(name)


# A method name and its native params.
ARGS = ("method", [])
CASES = [
    ("arcus._http_manager", "HTTPManager", "_call", ("private_request", "method", []), {}),
    ("arcus._http_manager", "SpotHTTPManager", "_call", ("private_request", "method", []), {}),
    ("aster._http_manager", "HTTPManager", "_native_response", ARGS, {"private": True}),
    ("aster._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("backpack._http_manager", "HTTPManager", "_native_public", ARGS, {}),
    ("backpack._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("binance._account_http", "AccountHTTP", "_native_private", ARGS, {}),
    ("binance._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("binance._trade_http", "TradeHTTP", "_native_private", ARGS, {}),
    ("bingx._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("bingx._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("bitget._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("bitget._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("bybit._earn_http", "EarnHTTP", "_earn_native_public", ARGS, {}),
    ("bybit._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("bybit._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("bybit._spot_x_http", "SpotXHTTP", "get_launchpool_projects", (1,), {}),
    ("extended._http_manager", "HTTPManager", "_native_public", ARGS, {}),
    ("extended._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("hyperliquid._http_manager", "HTTPManager", "_native_public", ARGS, {}),
    ("hyperliquid._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("kraken._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("kraken._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("lighter._http_manager", "HTTPManager", "_native_call", ("method", [], True), {}),
    ("mexc._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("mexc._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("okx._finance_http", "FinanceHTTP", "_native_finance_public", ARGS, {}),
    ("okx._http_manager", "HTTPManager", "_native_private", ARGS, {}),
    ("okx._market_http", "MarketHTTP", "_native_public", ARGS, {}),
    ("okx._public_http", "PublicHTTP", "_native_public", ARGS, {}),
    ("ondo._http_manager", "HTTPManager", "_call", ("private_request", "method", []), {}),
]


@pytest.mark.asyncio
@pytest.mark.parametrize("mode", ["sync", "async"])
@pytest.mark.parametrize(("module", "class_name", "method", "args", "kwargs"), CASES)
async def test_native_errors_keep_status_headers_and_item_results(
    mode: str,
    module: str,
    class_name: str,
    method: str,
    args: tuple[Any, ...],
    kwargs: dict[str, Any],
) -> None:
    """A rate limit keeps Retry-After, so a caller can wait the time the exchange asks."""
    prefix = "dcex.async_support." if mode == "async" else "dcex."
    manager_class = getattr(importlib.import_module(prefix + module), class_name)
    # Only the request path is exercised: no constructor, no credentials, no network.
    manager = object.__new__(manager_class)
    manager._native_client = _FailingNative()
    with pytest.raises(FailedRequestError) as raised:
        result = getattr(manager, method)(*args, **kwargs)
        if inspect.isawaitable(result):
            await result
    assert raised.value.status_code == 429
    assert raised.value.resp_headers == {"retry-after": "3"}
    assert raised.value.response_data == [{"ordId": "1", "sCode": "0"}]
    assert isinstance(raised.value.__cause__, _RateLimited)
