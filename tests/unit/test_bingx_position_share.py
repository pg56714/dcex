"""Position share image bytes, JSON errors and request checks through the native client."""

# ruff: noqa: ANN401, D103
from __future__ import annotations

import asyncio
import hashlib
import hmac
from collections.abc import AsyncIterator
from contextlib import asynccontextmanager
from typing import Any

import pytest
from aiohttp import web

PATH = "/openApi/swap/v1/user/positionShareImage"
PNG = b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR\xff\x80share"


@asynccontextmanager
async def _server(
    respond: web.Response | None = None,
) -> AsyncIterator[tuple[str, list[dict[str, Any]]]]:
    requests: list[dict[str, Any]] = []

    async def handle(request: web.Request) -> web.Response:
        requests.append(dict(request.query))
        assert request.headers["X-BX-APIKEY"] == "api-key"
        if respond is not None:
            return respond
        return web.Response(body=PNG, content_type="image/png")

    app = web.Application()
    app.router.add_get(PATH, handle)
    runner = web.AppRunner(app)
    await runner.setup()
    site = web.TCPSite(runner, "127.0.0.1", 0)
    await site.start()
    assert site._server is not None
    try:
        yield f"http://127.0.0.1:{site._server.sockets[0].getsockname()[1]}", requests
    finally:
        await runner.cleanup()


async def _call(base: str, asynchronous: bool, **kwargs: Any) -> bytes:
    from dcex.async_support.bingx.client import Client as AsyncClient
    from dcex.bingx.client import Client

    cls = AsyncClient if asynchronous else Client
    client = cls(
        api_key="api-key", api_secret="api-secret", preload_product_table=False, base_url=base
    )
    try:
        if asynchronous:
            await client.async_init()
            return await client.get_swap_position_share_image(**kwargs)
        return await asyncio.to_thread(client.get_swap_position_share_image, **kwargs)
    finally:
        if asynchronous:
            await client.close()
        else:
            client.close()


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_position_share_image_preserves_png_and_checks_errors(asynchronous: bool) -> None:
    async with _server() as (base, requests):
        image = await _call(
            base,
            asynchronous,
            symbol="BTC-USDT",
            position_id=2122713668259942402,
            template_id="profit_01",
            show_pnl_rate=False,
            show_referral_code=True,
        )
    assert image == PNG
    assert len(requests) == 1
    query = requests[0]
    signature = query.pop("signature")
    canonical = "&".join(f"{key}={value}" for key, value in sorted(query.items()))
    assert signature == hmac.new(b"api-secret", canonical.encode(), hashlib.sha256).hexdigest()
    assert query.pop("timestamp").isdigit()
    assert query == {
        "symbol": "BTC-USDT",
        "positionId": "2122713668259942402",
        "templateId": "profit_01",
        "showPnlRate": "false",
        "showReferralCode": "true",
    }

    error = web.json_response({"code": 100413, "msg": "position not found"})
    async with _server(error) as (base, requests):
        with pytest.raises(Exception, match="100413.*position not found"):
            await _call(base, asynchronous, symbol="BTC-USDT", position_id=7)
    assert len(requests) == 1


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    ("respond", "message"),
    [
        (lambda: web.json_response({"code": 0, "data": {}}), "JSON instead of a PNG"),
        (lambda: web.Response(body=b"GIF89a", content_type="image/png"), "not a PNG"),
    ],
    ids=["json-success", "not-png"],
)
async def test_position_share_image_rejects_non_png_answers(
    asynchronous: bool, respond: Any, message: str
) -> None:
    async with _server(respond()) as (base, requests):
        with pytest.raises(Exception, match=message):
            await _call(base, asynchronous, symbol="BTC-USDT", position_id=7)
    assert len(requests) == 1


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    ("kwargs", "message"),
    [
        ({"position_id": 0}, "positionId must be a positive integer"),
        ({"position_id": -3}, "positionId must be a positive integer"),
        ({"template_id": "bad id"}, "templateId takes 1 to 64"),
        ({"template_id": "t" * 65}, "templateId takes 1 to 64"),
        ({"symbol": " "}, "missing required parameter: symbol"),
        ({"recv_window": 60001}, "recvWindow must be between 1 and 60000"),
        ({"show_vip_info": "yes"}, "showVipInfo"),
    ],
)
async def test_position_share_image_checks_fields_before_sending(
    asynchronous: bool, kwargs: dict[str, Any], message: str
) -> None:
    async with _server() as (base, requests):
        with pytest.raises(Exception, match=message):
            await _call(base, asynchronous, **{"symbol": "BTC-USDT", "position_id": 7, **kwargs})
    assert requests == []
