# ruff: noqa: D100, D103

import importlib
from typing import Any

import pytest

EVENT = b'{"arg":{"channel":"orders"},"data":[]}'


def _native_replaying(*frames: bytes) -> type:
    """A native module whose WebSocket clients replay ``frames`` and count pings."""

    class Client:
        def __init__(self, *args: Any, **kwargs: Any) -> None:  # noqa: ANN401
            self.frames = list(frames)
            self.pings = 0

        async def ping(self) -> None:
            self.pings += 1

        async def recv(self) -> bytes:
            return self.frames.pop(0)

    class Native:
        OkxPublicWebSocketClient = Client
        OkxPrivateWebSocketClient = Client
        BitgetPublicWebSocketClient = Client
        BitgetPrivateWebSocketClient = Client
        HyperliquidPublicWebSocketClient = Client
        HyperliquidPrivateWebSocketClient = Client

    return Native


def _client(module: Any, kind: str) -> Any:  # noqa: ANN401
    if kind == "public":
        return module.public()
    return module.private(api_key="key", api_secret="secret", passphrase="passphrase")


@pytest.mark.asyncio
@pytest.mark.parametrize("exchange", ["okx", "bitget"])
@pytest.mark.parametrize("kind", ["public", "private"])
async def test_recv_skips_the_text_pong_reply_to_ping(
    monkeypatch: pytest.MonkeyPatch, exchange: str, kind: str
) -> None:
    pytest.importorskip("dcex._native")
    module = importlib.import_module(f"dcex.ws.{exchange}")
    monkeypatch.setattr(module, "_native", _native_replaying(b"pong", b"pong\n", EVENT))
    client = _client(module, kind)
    await client.ping()
    assert client._native_client.pings == 1
    assert await client.recv() == {"arg": {"channel": "orders"}, "data": []}


@pytest.mark.asyncio
@pytest.mark.parametrize("kind", ["public", "private"])
async def test_hyperliquid_ping_forwards_and_the_pong_is_an_event(
    monkeypatch: pytest.MonkeyPatch, kind: str
) -> None:
    pytest.importorskip("dcex._native")
    from dcex.ws import hyperliquid

    monkeypatch.setattr(hyperliquid, "_native", _native_replaying(b'{"channel":"pong"}'))
    client = hyperliquid.public() if kind == "public" else hyperliquid.private(user="0x" + "1" * 40)
    await client.ping()
    assert client._native_client.pings == 1
    assert await client.recv() == {"channel": "pong"}
