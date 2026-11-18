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


PRIVATE = ("method", [])
CASES = [
    ("arcus._http_manager", "HTTPManager", "_call", ("private_request", "method", []), {}),
    ("arcus._http_manager", "SpotHTTPManager", "_call", ("private_request", "method", []), {}),
    ("aster._http_manager", "HTTPManager", "_native_response", PRIVATE, {"private": True}),
    ("backpack._http_manager", "HTTPManager", "_native_public", PRIVATE, {}),
    ("backpack._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("binance._account_http", "AccountHTTP", "_native_private", PRIVATE, {}),
    ("binance._trade_http", "TradeHTTP", "_native_private", PRIVATE, {}),
    ("bingx._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("bitget._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("bybit._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("extended._http_manager", "HTTPManager", "_native_public", PRIVATE, {}),
    ("extended._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("hyperliquid._http_manager", "HTTPManager", "_native_public", PRIVATE, {}),
    ("hyperliquid._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("kraken._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("lighter._http_manager", "HTTPManager", "_native_call", ("method", [], True), {}),
    ("mexc._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
    ("okx._http_manager", "HTTPManager", "_native_private", PRIVATE, {}),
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
