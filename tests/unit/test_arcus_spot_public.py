"""Offline Arcus Spot and Perps route tests; no request reaches Arcus."""

# ruff: noqa: D103

import asyncio
import importlib
import json
from types import SimpleNamespace
from urllib.parse import parse_qs, urlsplit

import pytest

import dcex
import dcex.async_support as async_dcex
from dcex.arcus.client import Client as SyncPerpsClient
from dcex.arcus.spot import SpotClient as SyncSpotClient
from dcex.async_support.arcus.client import Client as AsyncPerpsClient
from dcex.async_support.arcus.spot import SpotClient as AsyncSpotClient
from tests.unit.native_http_helpers import _http_server

SELL = "0x" + "11" * 20
BUY = "0x" + "22" * 20
TAKER = "0x" + "33" * 20
SIGNATURE = "0x" + "44" * 65


def _signed_spot_quote(chain_id: int) -> dict[str, object]:
    return {
        "venue": "arcus",
        "chainId": chain_id,
        "taker": TAKER,
        "typedData": {
            "domain": {"chainId": chain_id},
            "primaryType": "PermitWitnessTransferFrom",
        },
        "signature": SIGNATURE,
    }


def _firm_spot_quote(chain_id: int) -> dict[str, object]:
    return {
        "venue": "arcus",
        "toSign": {
            "domain": {"chainId": chain_id},
            "primaryType": "PermitWitnessTransferFrom",
        },
    }


def test_arcus_spot_native_public_routes() -> None:
    native = pytest.importorskip("dcex._native")
    with _http_server({"ok": True}) as (base_url, received):
        client = native.ArcusSpotHttpClient(base_url=base_url, timeout=10)
        assert client.public_request_json("health", [])[2] == {"ok": True}
        assert received.get_nowait()["path"] == "/health"
        assert client.public_request_json("get_tokens", [])[2] == {"ok": True}
        tokens = received.get_nowait()
        assert tokens["method"] == "GET"
        assert tokens["path"] == "/v1/tokens"
        assert client.public_request_json(
            "get_price", [("sellToken", SELL), ("buyToken", BUY), ("sellAmount", "1000000")]
        )[2] == {"ok": True}
        price = received.get_nowait()
        assert price["method"] == "GET"
        assert urlsplit(price["path"]).path == "/v1/price"
        assert parse_qs(urlsplit(price["path"]).query)["sellAmount"] == ["1000000"]
        assert client.public_request_json(
            "get_quote",
            [
                ("sellToken", SELL),
                ("buyToken", BUY),
                ("sellAmount", "1000000"),
                ("taker", TAKER),
                ("slippageBps", "50"),
            ],
        )[2] == {"ok": True}
        request = received.get_nowait()
        assert request["method"] == "GET"
        assert urlsplit(request["path"]).path == "/v1/quote"
        query = parse_qs(urlsplit(request["path"]).query)
        assert query["chainId"] == ["4663"]
        assert query["sellAmount"] == ["1000000"]
        assert query["slippageBps"] == ["50"]
        with pytest.raises(ValueError, match="chainId"):
            client.public_request_json(
                "get_price",
                [
                    ("sellToken", SELL),
                    ("buyToken", BUY),
                    ("sellAmount", "1"),
                    ("chainId", "46630"),
                ],
            )


def test_arcus_spot_python_sync_public_methods() -> None:
    with _http_server({"ok": True}) as (base_url, received):
        client = SyncSpotClient(base_url=base_url)
        assert client.health() == {"ok": True}
        assert client.get_tokens() == {"ok": True}
        assert client.get_price(SELL, BUY, "1000000") == {"ok": True}
        assert client.get_quote(SELL, BUY, "1000000", TAKER, slippage_bps=50) == {"ok": True}
        client.close()
        requests = [received.get_nowait() for _ in range(4)]
        assert [request["method"] for request in requests] == ["GET"] * 4
        assert [urlsplit(request["path"]).path for request in requests] == [
            "/health",
            "/v1/tokens",
            "/v1/price",
            "/v1/quote",
        ]


def test_arcus_spot_key_is_explicit_and_separate_from_perps(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("ARCUS_API_KEY", "perps-key")
    monkeypatch.setenv("ARCUS_SPOT_MAINNET_API_KEY", "old-router-key")
    with _http_server({"ok": True}) as (base_url, received):
        public_client = SyncSpotClient(base_url=base_url)
        assert public_client.health() == {"ok": True}
        assert "x-api-key" not in received.get_nowait()
        public_client.close()

        partner_client = SyncSpotClient(api_key="partner-key", base_url=base_url)
        assert partner_client.health() == {"ok": True}
        assert received.get_nowait()["x-api-key"] == "partner-key"
        partner_client.close()


def test_arcus_spot_signed_submit_and_status_routes_are_complete() -> None:
    """Exercise the real submit/status routes against a local server only."""
    with _http_server({"ok": True}) as (base_url, received):
        client = SyncSpotClient(base_url=base_url)
        signed_quote = _signed_spot_quote(4663)
        assert client.submit_signed_quote(signed_quote) == {"ok": True}
        submit = received.get_nowait()
        assert submit["method"] == "POST"
        assert submit["path"] == "/v1/submit"
        assert json.loads(submit["body"]) == signed_quote

        tx_hash = "0x" + "55" * 32
        assert client.get_status(tx_hash) == {"ok": True}
        status_request = received.get_nowait()
        assert status_request["method"] == "GET"
        status = urlsplit(status_request["path"])
        assert status.path == "/v1/status"
        assert parse_qs(status.query) == {
            "chainId": ["4663"],
            "id": [tx_hash],
            "venue": ["arcus"],
        }


SERIES = {
    "underlying": "NVDA",
    "oracle": TAKER,
    "kind": "call",
    "strike": "192.5",
    "expiry": 1797494400,
}
SERIES_QUERY = {
    "chainId": ["4663"],
    "sellToken": [SELL],
    "buyToken": [BUY],
    "optionUnderlying": ["NVDA"],
    "optionOracle": [TAKER],
    "optionKind": ["call"],
    "optionStrike": ["192.5"],
    "optionStartTime": ["0"],
    "optionExpiry": ["1797494400"],
}
DEPOSIT = {
    "owner": TAKER,
    "accountIndex": 0,
    "token": SELL,
    "amount": "1000000",
    "destination": "bridgeVault",
    "anyoneCanExecuteCancel": False,
    "permitNonce": "7",
    "deadline": "1797494400",
    "signature": SIGNATURE,
}


@pytest.mark.parametrize("mode", ["sync", "async"])
def test_arcus_router_options_deployment_and_deposit_routes(mode: str) -> None:
    """Every new router method sends its documented route to a local server only."""
    tx_hash = "0x" + "55" * 32
    signed_quote = _signed_spot_quote(4663)
    instrument = {**SERIES, "startTime": 0, "mintCutoff": 1797400000}
    calls = [
        ("get_deployment", (), {}, "/v1/deployment", {}),
        (
            "get_options_book",
            ("NVDA",),
            {"expiry": 1797494400, "strike": "205"},
            "/v1/options/book",
            {"underlying": ["NVDA"], "expiry": ["1797494400"], "strike": ["205"]},
        ),
        (
            "get_option_price",
            (SELL, BUY),
            {**SERIES, "sell_amount": "1000"},
            "/v1/price",
            {**SERIES_QUERY, "sellAmount": ["1000"]},
        ),
        (
            "get_option_quote",
            (SELL, BUY, TAKER),
            {**SERIES, "buy_amount": "1000", "slippage_bps": 50},
            "/v1/quote",
            {**SERIES_QUERY, "buyAmount": ["1000"], "taker": [TAKER], "slippageBps": ["50"]},
        ),
        (
            "get_option_status",
            (tx_hash,),
            {},
            "/v1/status",
            {"chainId": ["4663"], "id": [tx_hash], "venue": ["arcus"]},
        ),
        (
            "get_status",
            (tx_hash,),
            {"venue": "zerox"},
            "/v1/status",
            {"chainId": ["4663"], "id": [tx_hash], "venue": ["zerox"]},
        ),
        (
            "submit_signed_option_quote",
            (signed_quote,),
            {"instrument": instrument},
            "/v1/submit",
            {**signed_quote, "instrument": instrument},
        ),
        ("submit_signed_deposit", (DEPOSIT,), {}, "/v1/deposit", DEPOSIT),
    ]

    async def check() -> None:
        with _http_server({"ok": True}) as (base_url, received):
            if mode == "sync":
                client = SyncSpotClient(base_url=base_url)
            else:
                client = await AsyncSpotClient(base_url=base_url).async_init()
            for method, args, kwargs, path, expected in calls:
                result = getattr(client, method)(*args, **kwargs)
                assert (await result if mode == "async" else result) == {"ok": True}
                request = received.get_nowait()
                url = urlsplit(request["path"])
                assert url.path == path, method
                if method.startswith("submit"):
                    assert request["method"] == "POST"
                    assert json.loads(request["body"]) == expected
                else:
                    assert request["method"] == "GET"
                    assert parse_qs(url.query) == expected, method
            closing = client.close()
            if mode == "async":
                await closing

    asyncio.run(check())


def test_arcus_options_reject_testnet_and_incomplete_series() -> None:
    client = SyncSpotClient(testnet=True)
    with pytest.raises(ValueError, match="mainnet only"):
        client.get_options_book("NVDA")
    client = SyncSpotClient()
    with pytest.raises(ValueError, match="exactly one of sellAmount or buyAmount"):
        client.get_option_price(SELL, BUY, **SERIES)
    with pytest.raises(ValueError, match="mintCutoff"):
        client.submit_signed_option_quote(
            _signed_spot_quote(4663), instrument={**SERIES, "startTime": 0}
        )
    with pytest.raises(ValueError, match="accountIndex"):
        client.submit_signed_deposit({**DEPOSIT, "accountIndex": 65536})


def test_arcus_spot_builds_submit_body_from_external_signature() -> None:
    client = SyncSpotClient()
    body = client.build_signed_quote(
        _firm_spot_quote(4663),
        TAKER,
        SIGNATURE,
        permits=[{"token": SELL}],
        route_tag="strategy-a",
    )
    assert body == {
        "venue": "arcus",
        "chainId": 4663,
        "taker": TAKER,
        "typedData": _firm_spot_quote(4663)["toSign"],
        "signature": SIGNATURE,
        "permits": [{"token": SELL}],
        "routeTag": "strategy-a",
    }

    with pytest.raises(ValueError, match="selected network"):
        client.build_signed_quote(_firm_spot_quote(46630), TAKER, SIGNATURE)


def test_arcus_factories_select_spot_by_default() -> None:
    """Market selection is per client, with Spot as the public default."""
    assert isinstance(dcex.arcus(), SyncSpotClient)
    assert isinstance(dcex.arcus(market="perps"), SyncPerpsClient)
    with pytest.raises(ValueError, match="market"):
        dcex.arcus(market="unknown")


def test_arcus_spot_python_async_public_methods() -> None:
    async def check() -> None:
        with _http_server({"ok": True}) as (base_url, received):
            client = await AsyncSpotClient(testnet=True, base_url=base_url).async_init()
            assert await client.health() == {"ok": True}
            assert await client.get_tokens() == {"ok": True}
            assert await client.get_price(SELL, BUY, "1000000") == {"ok": True}
            assert await client.get_quote(SELL, BUY, "1000000", TAKER) == {"ok": True}
            await client.close()
            requests = [received.get_nowait() for _ in range(4)]
            assert [request["method"] for request in requests] == ["GET"] * 4
            paths = [urlsplit(request["path"]) for request in requests]
            assert [path.path for path in paths] == [
                "/health",
                "/v1/tokens",
                "/v1/price",
                "/v1/quote",
            ]
            assert parse_qs(paths[-1].query)["chainId"] == ["46630"]

    asyncio.run(check())


def test_arcus_spot_async_key_is_explicit_and_separate_from_perps(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    monkeypatch.setenv("ARCUS_API_KEY", "perps-key")
    monkeypatch.setenv("ARCUS_SPOT_TESTNET_API_KEY", "old-router-key")

    async def check() -> None:
        with _http_server({"ok": True}) as (base_url, received):
            public_client = await AsyncSpotClient(testnet=True, base_url=base_url).async_init()
            assert await public_client.health() == {"ok": True}
            assert "x-api-key" not in received.get_nowait()
            await public_client.close()

            partner_client = await AsyncSpotClient(
                api_key="partner-key", testnet=True, base_url=base_url
            ).async_init()
            assert await partner_client.health() == {"ok": True}
            assert received.get_nowait()["x-api-key"] == "partner-key"
            await partner_client.close()

    asyncio.run(check())


def test_arcus_spot_wallet_python_wrappers_forward_to_native(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Wallet methods use the same Rust-backed request path in sync and async."""

    class NativeWalletStub:
        def __init__(self, **kwargs: object) -> None:
            self.options = kwargs

        def public_request_json(
            self, method_name: str, params: list[tuple[str, str]]
        ) -> tuple[int, dict[str, str], dict[str, object]]:
            return 200, {}, {"method": method_name, "params": params}

        async def public_request_json_async(
            self, method_name: str, params: list[tuple[str, str]]
        ) -> tuple[int, dict[str, str], dict[str, object]]:
            return self.public_request_json(method_name, params)

    native = SimpleNamespace(ArcusSpotHttpClient=NativeWalletStub)
    sync_module = importlib.import_module("dcex.arcus._http_manager")
    async_module = importlib.import_module("dcex.async_support.arcus._http_manager")
    monkeypatch.setattr(sync_module, "load_native", lambda: native)
    monkeypatch.setattr(async_module, "load_native", lambda: native)
    monkeypatch.setenv("ARCUS_ADDRESS", TAKER)

    default_client = SyncSpotClient()
    assert default_client._native_client.options["wallet_address"] == TAKER

    client = SyncSpotClient(wallet_address=TAKER, rpc_url="http://rpc.local")
    assert client._native_client.options["wallet_address"] == TAKER
    assert client.get_native_balance()["method"] == "get_native_balance"
    assert client.get_token_balance(SELL)["params"] == [("token", SELL)]
    assert client.get_allowance(SELL)["method"] == "get_allowance"
    assert client.get_balances(tokens=[SELL])["params"] == [("tokens_json", json.dumps([SELL]))]
    assert client.get_balances(tokens=[SELL], include_wrapped=False)["params"] == [
        ("tokens_json", json.dumps([SELL])),
        ("include_wrapped", "false"),
    ]
    assert client.get_block_number()["method"] == "get_block_number"
    assert client.get_transaction_receipt("0x" + "55" * 32)["method"] == ("get_transaction_receipt")
    assert client.get_trade_history(100, 200, token_in=SELL)["params"] == [
        ("from_block", "100"),
        ("to_block", "200"),
        ("token_in", SELL),
    ]

    async def check() -> None:
        default_async_client = await AsyncSpotClient().async_init()
        assert default_async_client._native_client.options["wallet_address"] == TAKER
        async_client = await AsyncSpotClient(wallet_address=TAKER).async_init()
        assert (await async_client.get_native_balance())["method"] == "get_native_balance"
        assert (await async_client.get_token_balance(SELL))["method"] == "get_token_balance"
        assert (await async_client.get_balances(tokens=[SELL]))["method"] == "get_balances"
        assert (await async_client.get_allowance(SELL))["method"] == "get_allowance"
        assert (await async_client.get_block_number())["method"] == "get_block_number"
        assert (await async_client.get_transaction_receipt("0x" + "55" * 32))["method"] == (
            "get_transaction_receipt"
        )
        assert (await async_client.get_trade_history(100))["method"] == "get_trade_history"

    asyncio.run(check())


def test_arcus_async_factory_market_selection() -> None:
    """The async entry point mirrors sync Spot and Perps selection."""

    async def check() -> None:
        assert isinstance(await async_dcex.arcus(), AsyncSpotClient)
        assert isinstance(await async_dcex.arcus(market="perps"), AsyncPerpsClient)
        with pytest.raises(ValueError, match="market"):
            await async_dcex.arcus(market="unknown")

    asyncio.run(check())


def test_arcus_perps_signed_order_and_cancel_routes_are_complete(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    """Verify Perps market lookup, signing, order and cancellation locally."""
    monkeypatch.delenv("ARCUS_API_KEY", raising=False)
    market_response = {
        "markets": [
            {
                "marketId": 1,
                "marketDisplayName": "BTC-USD",
                "baseAsset": "BTC",
                "quoteAsset": "USD",
                "status": "ONLINE",
                "tickSize": "0.1",
                "stepSize": "0.001",
                "minOrderSize": "0.001",
                "maxOrderSize": "100",
                "minOrderNotional": "1",
            }
        ]
    }
    with _http_server(market_response) as (base_url, received):
        client = SyncPerpsClient(
            api_secret="00" * 32,
            address="0x" + "66" * 20,
            base_url=base_url,
        )
        client.place_order("BTC-USD-SWAP", "BUY", "100", "0.01")
        assert urlsplit(received.get_nowait()["path"]).path == "/v1/markets"
        placed = received.get_nowait()
        assert urlsplit(placed["path"]).path == "/v1/placeOrder"
        assert placed["x-api-key"]
        assert placed["x-signature"]
        assert json.loads(placed["body"])["marketId"] == 1

        client.cancel_order("BTC-USD-SWAP", "order-1")
        # The market list fetched for the order is reused by the cancel.
        cancelled = received.get_nowait()
        assert urlsplit(cancelled["path"]).path == "/v1/cancelOrder"
        assert json.loads(cancelled["body"])["orderId"] == "order-1"
