"""Official Alpha, Backpack, Bitget and Hyperliquid stream messages."""

import asyncio
import base64
import hashlib
import hmac
import json
from pathlib import Path

import pytest
from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey

from dcex.ws import backpack, binance, bitget, hyperliquid
from tests.unit.test_ws_okx_protocol_coverage import peer as login_peer
from tests.unit.ws_official_examples import load_operations
from tests.unit.ws_test_peer import echo_peer

ROOT = Path(__file__).resolve().parents[2]
CASES = json.loads((ROOT / "tests/fixtures/ws_stream_cases.json").read_text(encoding="utf-8"))
BITGET_CASES = [
    (op["row"], msg)
    for op in load_operations("bitget")
    for msg in op["examples"]
    if msg["op"] == "subscribe"
]
BITGET_SOURCES = {op["row"]: op["official_source"] for op in load_operations("bitget")}


def bitget_socket(source: str) -> tuple[str, bool]:
    """Return the official socket path for a documentation page and whether it logs in."""
    if "/docs/uta/websocket/sbe/" in source:
        return "/v3/ws/public/sbe", False
    if "/docs/uta/" in source:
        # Reality pages sit under .../reality/public/ but need an authenticated connection.
        private = "/private/" in source or "/reality/" in source
        return ("/v3/ws/private" if private else "/v3/ws/public"), private
    private = "/private/" in source
    return ("/v2/ws/private" if private else "/v2/ws/public"), private


@pytest.mark.asyncio
@pytest.mark.parametrize("case", CASES, ids=lambda c: str(c["row"]) + "-" + c["stream"])
async def test_documented_stream(case):
    exchange, stream = case["exchange"], case["stream"]
    key = Ed25519PrivateKey.from_private_bytes(bytes(range(32)))
    async with echo_peer() as (url, received):
        private = exchange == "backpack" and stream.startswith("account.")
        if exchange == "binance":
            client = binance.PublicClient(profile="alpha", base_url=url, timeout=10)
        elif private:
            client = backpack.PrivateClient(
                "offline-key", base64.b64encode(bytes(range(32))).decode(), base_url=url, timeout=10
            )
        else:
            client = backpack.PublicClient(base_url=url, timeout=10)
        try:
            await client.connect()
            for operation in ("subscribe", "unsubscribe"):
                request_id = await getattr(client, operation)([stream])
                event = await asyncio.wait_for(client.recv(), 10)
                expected = {"method": operation.upper(), "params": [stream]}
                if exchange == "binance":
                    expected["id"] = request_id
                if private and operation == "subscribe":
                    signature = event["signature"]
                    assert signature[0] == "offline-key"
                    assert signature[2].isdigit()
                    assert signature[3] == "5000"
                    payload = f"instruction=subscribe&timestamp={signature[2]}&window=5000"
                    key.public_key().verify(base64.b64decode(signature[1]), payload.encode())
                    expected["signature"] = signature
                assert event == expected
        finally:
            await client.close()
    assert len(received) == 2


def test_alpha_default_url():
    assert (
        binance.PublicClient(profile="alpha")._native_client.url()
        == "wss://nbstream.binance.com/w3w/wsa/stream/stream"
    )


@pytest.mark.asyncio
@pytest.mark.parametrize(("row", "message"), BITGET_CASES)
async def test_bitget_margin_and_sbe(row, message):
    arg = message["args"][0]
    path, private = bitget_socket(BITGET_SOURCES[row])
    sbe = path.endswith("/sbe")
    channel = arg.get("topic", arg.get("channel"))
    async with login_peer(path) as (url, received):
        if private:
            client = bitget.PrivateClient("key", "secret", "passphrase", base_url=url, timeout=10)
        elif sbe:
            client = bitget.sbe_public(arg["instType"], base_url=url, timeout=10)
        else:
            # Margin parameter topics always send instType uta; any client type works.
            inst_type = "SPOT" if arg["instType"] == "uta" else arg["instType"]
            client = bitget.PublicClient(inst_type, base_url=url, timeout=10)
        try:
            await client.connect()
            for op in ("subscribe", "unsubscribe"):
                method = getattr(client, op + "_channel")
                if private:
                    await method(
                        arg["instType"],
                        channel,
                        arg.get("symbol", arg.get("instId")),
                        arg.get("coin"),
                    )
                else:
                    # instruments takes no symbol; margin-loan and margin-coins take a coin.
                    await method(channel, arg.get("symbol", arg.get("instId", arg.get("coin", ""))))
                expected = {"op": op, "args": [arg]}
                assert await asyncio.wait_for(client.recv(), 10) == expected
        finally:
            await client.close()
    if private:
        auth = received[0]["args"][0]
        preimage = auth["timestamp"] + "GET/user/verify"
        assert (
            auth["sign"]
            == base64.b64encode(
                hmac.new(b"secret", preimage.encode(), hashlib.sha256).digest()
            ).decode()
        )
    assert received[-1] == {"op": "unsubscribe", "args": [arg]}


@pytest.mark.asyncio
async def test_sbe_preserves_binary_frame():
    # A binary frame must never be coerced through UTF-8/JSON by the wrapper.
    frame = bytes.fromhex("3800ea0301000200") + bytes(range(56)) + b"\x07BTCUSDT"
    async with echo_peer("/v3/ws/public/sbe", events=[frame]) as (url, _):
        client = bitget.sbe_public(base_url=url, timeout=10)
        try:
            await client.connect()
            assert await asyncio.wait_for(client.recv_bytes(), 10) == frame
        finally:
            await client.close()


@pytest.mark.asyncio
async def test_hyperliquid_documented_legacy_web_data():
    subscription = {"type": "webData", "user": "0x" + "11" * 20}
    async with echo_peer() as (url, received):
        client = hyperliquid.PublicClient(base_url=url, timeout=10)
        try:
            await client.connect()
            await client.subscribe(subscription)
            assert await asyncio.wait_for(client.recv(), 10) == {
                "method": "subscribe",
                "subscription": subscription,
            }
        finally:
            await client.close()
    assert len(received) == 1
