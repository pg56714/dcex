"""Offline coverage for exchange endpoint wrapper methods."""
# ruff: noqa: ANN401, D101, D102, D103

from __future__ import annotations

import ast
import base64
import inspect
import json
from dataclasses import dataclass
from importlib import import_module
from pathlib import Path
from typing import Any

import pytest

from dcex.registry import ASYNC_EXCHANGES, SYNC_EXCHANGES
from dcex.utils.common import Common

ROOT = Path(__file__).resolve().parents[2]
ENDPOINT_FILE_SUFFIXES = (
    "_account_http.py",
    "_asset_http.py",
    "_market_http.py",
    "_position_http.py",
    "_public_http.py",
    "_trade_http.py",
    "_trading_http.py",
    "_withdrawals_http.py",
    "_transfers_http.py",
    "_batch_http.py",
    "_institutional_http.py",
    "_pay_http.py",
    "_custody_http.py",
)
NO_REQUEST_METHODS = {
    "api_key_restrictions_message",
    "change_api_key_message",
    "check_client",
    "create_auth_token",
    "get_listen_key",
    "sign_cancel_all_orders",
    "sign_cancel_order",
    "sign_create_order",
    "sign_modify_order",
    "sign_update_leverage",
    "sign_update_margin",
}


@dataclass(frozen=True)
class EndpointCase:
    mode: str
    exchange: str
    method_name: str
    client_kind: str = "client"

    @property
    def id(self) -> str:
        variant = "spot-" if self.client_kind == "spot" else ""
        return f"{self.mode}-{self.exchange}-{variant}{self.method_name}"


class FakePTM:
    """Product table stand-in with enough behavior for endpoint wrapper tests."""

    def get_exchange_symbol(self, exchange: Common | str, product_symbol: str | None = None) -> str:
        if exchange == Common.BACKPACK or str(exchange) == Common.BACKPACK.value:
            return "BTC_USDC" if product_symbol and "SPOT" in product_symbol else "BTC_USDC_PERP"
        if exchange == Common.HYPERLIQUID or str(exchange) == Common.HYPERLIQUID.value:
            return '["BTC",0]'
        if exchange == Common.OKX or str(exchange) == Common.OKX.value:
            return product_symbol or "BTC-USDT-SWAP"
        if exchange == Common.KRAKEN or str(exchange) == Common.KRAKEN.value:
            return "XBTUSDT" if product_symbol and "SPOT" in product_symbol else "PF_XBTUSD"
        if exchange == Common.LIGHTER or str(exchange) == Common.LIGHTER.value:
            return "0"
        if exchange == Common.MEXC or str(exchange) == Common.MEXC.value:
            return "BTCUSDT" if product_symbol and "SPOT" in product_symbol else "BTC_USDT"
        return "BTCUSDT"

    def get_product_type(self, exchange: Common | str, product_symbol: str | None = None) -> str:
        if product_symbol and "SPOT" in product_symbol:
            return "spot"
        return "swap"

    def get_exchange_type(self, exchange: Common | str, product_symbol: str | None = None) -> str:
        if exchange == Common.OKX or str(exchange) == Common.OKX.value:
            return "SPOT" if product_symbol and "SPOT" in product_symbol else "SWAP"
        if exchange == Common.BINANCE or str(exchange) == Common.BINANCE.value:
            return "spot" if product_symbol and "SPOT" in product_symbol else "future"
        if exchange == Common.BYBIT or str(exchange) == Common.BYBIT.value:
            return "spot" if product_symbol and "SPOT" in product_symbol else "linear"
        return "swap"


class FakeAsyncResponse:
    def json(self) -> dict[str, str]:
        return {"listenKey": "test-listen-key"}


class FakeSyncResponse:
    status_code = 200
    headers: dict[str, str] = {}

    def json(self) -> dict[str, str]:
        return {"listenKey": "test-listen-key"}


class FakeArcusSigning:
    def sign_websocket_request(self, request_id, method_name, params):
        self.calls.append({"method": "NATIVE_SIGN_WS", "path": method_name, "params": params})
        return json.dumps({"id": request_id, "request": {"method": method_name}})

    async def sign_websocket_request_async(self, request_id, method_name, params):
        return self.sign_websocket_request(request_id, method_name, params)

    def build_signed_quote_json(self, quote, taker, signature, permits, route_tag, builder_fee_bps):
        self.calls.append({"method": "NATIVE_BUILD_QUOTE", "quote": json.loads(quote)})
        return {"quote": json.loads(quote), "taker": taker, "signature": signature}


class FakeSyncNativePublicClient(FakeArcusSigning):
    def export_swap_income(self, params: list[tuple[str, str]]) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "export_swap_income", "params": params}
        )
        return b"binary-response"

    def get_swap_position_share_image(self, params: list[tuple[str, str]]) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "get_swap_position_share_image", "params": params}
        )
        return b"binary-response"

    def retrieve_spot_export(self, id: str) -> bytes:
        self.calls.append({"method": "NATIVE_BYTES", "path": "retrieve_spot_export", "params": id})
        return b"binary-response"

    def get_sbe_orderbook(self, inst_id_code: int) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "get_sbe_orderbook", "params": inst_id_code}
        )
        return b"binary-response"

    def __init__(self, calls: list[dict[str, Any]]) -> None:
        self.calls = calls

    @staticmethod
    def chain_id() -> int:
        return 304  # Lighter mainnet, for api_key_restrictions_message

    @staticmethod
    def _body(method_name: str) -> object:
        if "listen_key" in method_name:
            return {"listenKey": "test-listen-key"}
        return {"ok": True}

    def public_request_json(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, dict[str, str], object]:
        self.calls.append({"method": "NATIVE_PUBLIC", "path": method_name, "query": params})
        return 200, {"x-response": "native"}, self._body(method_name)

    def private_request_json(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, dict[str, str], object]:
        self.calls.append({"method": "NATIVE_PRIVATE", "path": method_name, "query": params})
        return 200, {"x-response": "native"}, self._body(method_name)

    def create_auth_token(
        self,
        deadline: int | None = None,
        api_key_index: int | None = None,
    ) -> str:
        self.calls.append(
            {
                "method": "NATIVE_AUTH_TOKEN",
                "deadline": deadline,
                "api_key_index": api_key_index,
            }
        )
        return "test-auth-token"

    def change_api_key_message(
        self,
        new_pubkey: str,
        nonce: int,
        api_key_index: int | None = None,
        expired_at: int | None = None,
    ) -> str:
        self.calls.append(
            {
                "method": "NATIVE_CHANGE_API_KEY_MESSAGE",
                "new_pubkey": new_pubkey,
                "nonce": nonce,
                "api_key_index": api_key_index,
                "expired_at": expired_at,
            }
        )
        return "test-l1-message"

    def check_client(self) -> None:
        self.calls.append({"method": "NATIVE_CHECK_CLIENT"})
        return None

    def sign_request(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, str, str, None]:
        self.calls.append({"method": "NATIVE_SIGN", "path": method_name, "query": params})
        return 1, "{}", "test-tx-hash", None


class FakeAsyncNativePublicClient(FakeArcusSigning):
    async def export_swap_income_async(self, params: list[tuple[str, str]]) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "export_swap_income", "params": params}
        )
        return b"binary-response"

    async def get_swap_position_share_image_async(
        self, params: list[tuple[str, str]]
    ) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "get_swap_position_share_image", "params": params}
        )
        return b"binary-response"

    async def retrieve_spot_export_async(self, id: str) -> bytes:
        self.calls.append({"method": "NATIVE_BYTES", "path": "retrieve_spot_export", "params": id})
        return b"binary-response"

    async def get_sbe_orderbook_async(self, inst_id_code: int) -> bytes:
        self.calls.append(
            {"method": "NATIVE_BYTES", "path": "get_sbe_orderbook", "params": inst_id_code}
        )
        return b"binary-response"

    def __init__(self, calls: list[dict[str, Any]]) -> None:
        self.calls = calls

    @staticmethod
    def chain_id() -> int:
        return 304  # Lighter mainnet, for api_key_restrictions_message

    @staticmethod
    def _body(method_name: str) -> object:
        if "listen_key" in method_name:
            return {"listenKey": "test-listen-key"}
        return {"ok": True}

    async def public_request_json_async(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, dict[str, str], object]:
        self.calls.append({"method": "NATIVE_PUBLIC", "path": method_name, "query": params})
        return 200, {"x-response": "native"}, self._body(method_name)

    async def private_request_json_async(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, dict[str, str], object]:
        self.calls.append({"method": "NATIVE_PRIVATE", "path": method_name, "query": params})
        return 200, {"x-response": "native"}, self._body(method_name)

    def create_auth_token(
        self,
        deadline: int | None = None,
        api_key_index: int | None = None,
    ) -> str:
        self.calls.append(
            {
                "method": "NATIVE_AUTH_TOKEN",
                "deadline": deadline,
                "api_key_index": api_key_index,
            }
        )
        return "test-auth-token"

    def change_api_key_message(
        self,
        new_pubkey: str,
        nonce: int,
        api_key_index: int | None = None,
        expired_at: int | None = None,
    ) -> str:
        self.calls.append(
            {
                "method": "NATIVE_CHANGE_API_KEY_MESSAGE",
                "new_pubkey": new_pubkey,
                "nonce": nonce,
                "api_key_index": api_key_index,
                "expired_at": expired_at,
            }
        )
        return "test-l1-message"

    async def check_client_async(self) -> None:
        self.calls.append({"method": "NATIVE_CHECK_CLIENT"})
        return None

    async def sign_request_async(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> tuple[int, str, str, None]:
        self.calls.append({"method": "NATIVE_SIGN", "path": method_name, "query": params})
        return 1, "{}", "test-tx-hash", None


class FakeSyncHyperliquidMarket:
    def __init__(self, *args: object, **kwargs: object) -> None:
        return None

    def get_meta_and_asset_ctxs(self) -> list[Any]:
        return [{}, [{"midPx": "100.0"}]]

    def close(self) -> None:
        return None


class FakeAsyncHyperliquidMarket:
    def __init__(self, *args: object, **kwargs: object) -> None:
        return None

    async def async_init(self) -> FakeAsyncHyperliquidMarket:
        return self

    async def get_meta_and_asset_ctxs(self) -> list[Any]:
        return [{}, [{"midPx": "100.0"}]]

    async def close(self) -> None:
        return None


def _endpoint_method_names(mode: str, exchange: str, client_kind: str = "client") -> list[str]:
    base = ROOT / "dcex"
    if mode == "async":
        base /= "async_support"
    exchange_dir = base / exchange

    names: list[str] = []
    for path in sorted(exchange_dir.glob("*.py")):
        if not path.name.endswith(ENDPOINT_FILE_SUFFIXES):
            continue
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for cls in [node for node in tree.body if isinstance(node, ast.ClassDef)]:
            if exchange == "arcus" and cls.name.startswith("Spot") != (client_kind == "spot"):
                continue
            for node in cls.body:
                if isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    if not node.name.startswith("_") and node.name not in {"async_init", "close"}:
                        names.append(node.name)
    return sorted(set(names))


def _endpoint_parameter_signatures(
    mode: str,
    exchange: str,
) -> dict[tuple[str, str, str], tuple[object, ...]]:
    base = ROOT / "dcex"
    if mode == "async":
        base /= "async_support"
    exchange_dir = base / exchange

    def source(node: ast.expr | None) -> str | None:
        return ast.unparse(node) if node is not None else None

    signatures: dict[tuple[str, str, str], tuple[object, ...]] = {}
    for path in sorted(exchange_dir.glob("*.py")):
        if not path.name.endswith(ENDPOINT_FILE_SUFFIXES):
            continue
        tree = ast.parse(path.read_text(encoding="utf-8"))
        for cls in [node for node in tree.body if isinstance(node, ast.ClassDef)]:
            for node in cls.body:
                if not isinstance(node, (ast.FunctionDef, ast.AsyncFunctionDef)):
                    continue
                if node.name.startswith("_") or node.name in {"async_init", "close"}:
                    continue

                positional = node.args.posonlyargs + node.args.args
                defaults = [None] * (len(positional) - len(node.args.defaults))
                defaults.extend(node.args.defaults)
                positional_signature = tuple(
                    (argument.arg, source(argument.annotation), source(default))
                    for argument, default in zip(positional, defaults, strict=True)
                )
                keyword_signature = tuple(
                    (argument.arg, source(argument.annotation), source(default))
                    for argument, default in zip(
                        node.args.kwonlyargs,
                        node.args.kw_defaults,
                        strict=True,
                    )
                )
                signatures[(path.name, cls.name, node.name)] = (
                    positional_signature,
                    keyword_signature,
                    None
                    if node.args.vararg is None
                    else (node.args.vararg.arg, source(node.args.vararg.annotation)),
                    None
                    if node.args.kwarg is None
                    else (node.args.kwarg.arg, source(node.args.kwarg.annotation)),
                )
    return signatures


def _cases(mode: str, exchanges: tuple[str, ...]) -> list[EndpointCase]:
    return [
        EndpointCase(mode=mode, exchange=exchange, method_name=name, client_kind=kind)
        for exchange in exchanges
        for kind in (("client", "spot") if exchange == "arcus" else ("client",))
        for name in _endpoint_method_names(mode, exchange, kind)
    ]


SYNC_CASES = _cases("sync", SYNC_EXCHANGES)
ASYNC_CASES = _cases("async", ASYNC_EXCHANGES)


@pytest.mark.parametrize("exchange", sorted(set(SYNC_EXCHANGES) & set(ASYNC_EXCHANGES)))
def test_sync_async_endpoint_parameter_signatures_match(exchange: str) -> None:
    assert _endpoint_parameter_signatures(
        "sync",
        exchange,
    ) == _endpoint_parameter_signatures("async", exchange)


def _client_class(mode: str, exchange: str, client_kind: str = "client") -> type:
    module_name = f"dcex.{exchange}.{client_kind}"
    if mode == "async":
        module_name = f"dcex.async_support.{exchange}.{client_kind}"
    return getattr(import_module(module_name), "SpotClient" if client_kind == "spot" else "Client")


def _client_kwargs(exchange: str, client_kind: str = "client") -> dict[str, Any]:
    if exchange == "arcus":
        if client_kind == "spot":
            return {"wallet_address": "0x" + "1" * 40}
        return {"address": "0x" + "1" * 40, "account_index": 0}
    kwargs: dict[str, Any] = {"preload_product_table": False}
    if exchange == "aster":
        kwargs.update(
            user_address="0x0000000000000000000000000000000000000002",
            signer_address="0x0000000000000000000000000000000000000001",
            private_key="0x" + "1" * 64,
        )
    elif exchange == "backpack":
        kwargs.update(
            api_key=base64.b64encode(b"2" * 32).decode(),
            api_secret=base64.b64encode(b"1" * 32).decode(),
        )
    elif exchange in {"binance", "bingx", "bybit", "mexc"}:
        kwargs.update(api_key="api-key", api_secret="api-secret")
    elif exchange in {"bitget", "okx"}:
        kwargs.update(api_key="api-key", api_secret="api-secret", passphrase="passphrase")
    elif exchange == "kraken":
        kwargs.update(
            spot_api_key="api-key",
            spot_api_secret="api-secret",
            futures_api_key="api-key",
            futures_api_secret="api-secret",
        )
    elif exchange == "hyperliquid":
        kwargs.update(
            wallet_address="0x0000000000000000000000000000000000000001",
            private_key="0x" + "1" * 64,
        )
    elif exchange == "lighter":
        kwargs.update(account_index=1, api_key_index=2, api_private_key="1" * 80)
    return kwargs


def _wire_sync(client: Any) -> list[dict[str, Any]]:
    calls: list[dict[str, Any]] = []
    client.ptm = FakePTM()

    def fake_request(
        method: str,
        path: object,
        query: Any = None,
        body: Any = None,
        **kwargs: object,
    ) -> dict[str, Any]:
        calls.append(
            {"method": method, "path": path, "query": query, "body": body, "kwargs": kwargs}
        )
        if getattr(path, "name", "") in {"LISTEN_KEY", "USER_DATA_STREAM"} or "listenKey" in str(
            path
        ):
            return {"listenKey": "test-listen-key"}
        if "nextNonce" in str(path):
            return {"nonce": 1}
        return {"ok": True}

    client._request = fake_request
    if hasattr(client, "_native_public") or getattr(client, "EXCHANGE", None) == Common.ARCUS:
        client._native_client = FakeSyncNativePublicClient(calls)
    return calls


def _wire_async(client: Any) -> list[dict[str, Any]]:
    calls: list[dict[str, Any]] = []
    client.ptm = FakePTM()

    async def fake_request(
        method: str,
        path: object,
        query: Any = None,
        body: Any = None,
        **kwargs: object,
    ) -> dict[str, Any]:
        calls.append(
            {"method": method, "path": path, "query": query, "body": body, "kwargs": kwargs}
        )
        if getattr(path, "name", "") in {"LISTEN_KEY", "USER_DATA_STREAM"} or "listenKey" in str(
            path
        ):
            return {"listenKey": "test-listen-key"}
        if "nextNonce" in str(path):
            return {"nonce": 1}
        return {"ok": True}

    client._request = fake_request
    if hasattr(client, "_native_public") or getattr(client, "EXCHANGE", None) == Common.ARCUS:
        client._native_client = FakeAsyncNativePublicClient(calls)
    return calls


def _product_symbol(exchange: str, method_name: str) -> str:
    if exchange == "hyperliquid":
        return "BTC-USD-SWAP"
    if exchange == "kraken":
        return "BTC-USDT-SPOT" if "spot" in method_name else "BTC-USD-SWAP"
    if exchange == "backpack":
        return "BTC-USDC-SPOT" if "spot" in method_name else "BTC-USDC-SWAP"
    if "spot" in method_name:
        return "BTC-USDT-SPOT"
    return "BTC-USDT-SWAP"


def _sample_order(exchange: str) -> dict[str, Any]:
    if exchange == "aster":
        return {
            "product_symbol": "BTC-USDT-SWAP",
            "side": "BUY",
            "type": "LIMIT",
            "quantity": "1",
            "price": "1",
        }
    if exchange == "okx":
        return {
            "instId": "BTC-USDT-SWAP",
            "tdMode": "cross",
            "side": "buy",
            "ordType": "limit",
            "sz": "1",
            "px": "100",
        }
    if exchange == "bitget":
        return {
            "symbol": "BTCUSDT",
            "side": "buy",
            "orderType": "limit",
            "force": "gtc",
            "size": "1",
            "price": "1",
        }
    if exchange == "mexc":
        return {
            "product_symbol": "BTC-USDT-SPOT",
            "side": "BUY",
            "type": "LIMIT",
            "quantity": "1",
            "price": "1",
        }
    if exchange == "backpack":
        return {
            "product_symbol": "BTC-USDC-SPOT",
            "side": "Bid",
            "orderType": "Limit",
            "quantity": "1",
            "price": "1",
        }
    return {"symbol": "BTCUSDT", "side": "Buy", "orderType": "Limit", "qty": "1", "price": "1"}


def _sample_value(case: EndpointCase, parameter: inspect.Parameter) -> Any:
    name = parameter.name
    method_name = case.method_name

    if case.exchange == "arcus" and name == "signed_transfer":
        return {"amount": "1", "sourceSubaccount": "1", "targetSubaccount": "2"}
    if case.exchange == "arcus" and name in {"quote", "signed_quote", "preferences", "body"}:
        return {"id": "fixture", "amount": "1"}
    if case.exchange == "arcus" and name == "cancels":
        return [{"product_symbol": "BTC-USD-SWAP", "order_id": "1"}]

    if name == "body" and method_name == "submit_internal_transfer":
        return {"amount": "1", "sourceSubaccount": "1", "targetSubaccount": "2"}
    if name == "product_symbol":
        return _product_symbol(case.exchange, method_name)
    if name in {"product_symbols"}:
        return [_product_symbol(case.exchange, method_name)]
    if name in {"side"}:
        if case.exchange == "aster":
            return "BUY"
        if case.exchange == "backpack":
            return "Bid"
        if case.exchange == "mexc" and "contract" in method_name:
            return 1
        if case.exchange == "bybit":
            return "Buy"
        return "buy"
    if name in {"isBuy", "reduceOnly", "isCross", "randomize", "dual_mode"}:
        return True
    if name in {"is_ask", "reduce_only"}:
        return False
    if name in {"mxDeductEnable"}:
        return True
    if name in {"type", "type_"}:
        if case.exchange == "mexc" and "contract" in method_name:
            return 1
        return "limit"
    if name in {"orderType"}:
        if case.exchange == "bitget":
            return "limit"
        return "Limit"
    if name in {"tdMode", "mgnMode"}:
        return "cross"
    if name in {"ordType"}:
        return "limit"
    if name in {"ordertype"}:
        return "limit"
    if name in {"productType"}:
        return "USDT-FUTURES"
    if name in {"category"}:
        return "linear"
    if name in {"instType"}:
        return "SPOT"
    if name in {"ccy", "currency", "coin", "quoteCoin", "baseCoin", "asset", "unit"}:
        return "USDT"
    if name in {"settleCoin"}:
        return "USDT"
    if name in {"marginCoin"}:
        return "USDT"
    if name in {"marginMode"}:
        return "crossed"
    if name in {"holdSide"}:
        return "long"
    if name in {"force"}:
        return "gtc"
    if name in {"assetType"}:
        return "all"
    if name in {"symbol"}:
        if case.exchange == "backpack":
            return "USDC" if "borrow" in method_name or "withdrawal" in method_name else "BTC_USDC"
        return "BTCUSDT"
    if name in {"blockchain"}:
        return "Solana"
    if name in {"country"}:
        return "US"
    if name in {"marketType"}:
        return "SPOT"
    if name in {"sortDirection"}:
        return "Desc"
    if name in {"source"}:
        return "TradingFees"
    if name in {"borrow"}:
        if method_name == "get_borrow_lend_liquidation_price":
            return {"symbol": "USDC", "quantity": "1", "side": "Borrow"}
        return "eyJzeW1ib2wiOiJVU0RDIiwicXVhbnRpdHkiOiIxIiwic2lkZSI6IkJvcnJvdyJ9"
    if name in {"orders"} and case.exchange == "backpack":
        return [_sample_order(case.exchange)]
    if name in {"contract"}:
        return "BTC_USDT"
    if name in {"path"}:
        return "futures"
    if name in {"tif", "timeInForce"}:
        return "GTC"
    if name in {"posMode"}:
        return "net_mode"
    if name in {"positionMode"}:
        return 1
    if name in {"greeksType"}:
        return "PA"
    if name in {"spotMarginMode", "marginType"}:
        return "REGULAR_MARGIN"
    if name in {"cancelReplaceMode"}:
        return "STOP_ON_FAILURE"
    if name in {"positionSide"}:
        return "LONG"
    if name in {"positionType", "openType"}:
        return 1
    if name in {"dualSidePosition"}:
        return "true"
    if name in {"status", "state"}:
        return "open"
    if name in {"timeframe"}:
        return "1m"
    if name in {"user", "wallet_address"}:
        return "0x0000000000000000000000000000000000000001"
    if name in {"request", "orders", "batchOrders"}:
        return [_sample_order(case.exchange)]
    if name == "items" and method_name == "create_chain_batch_transfer_signed":
        # The exact JSON array string the main wallet signed.
        return '[{"toAddress":"0x0000000000000000000000000000000000000002","asset":"USDT","amount":"1"}]'
    if name in {"subOrderList"}:
        if case.exchange == "aster":
            return [
                {
                    "strategySubId": "1",
                    "securityType": "USDT_FUTURES",
                    "symbol": "BTCUSDT",
                    "side": "BUY",
                    "type": "LIMIT",
                    "quantity": "1",
                    "price": "1",
                    "timeInForce": "GTC",
                },
                {
                    "strategySubId": "2",
                    "securityType": "USDT_FUTURES",
                    "symbol": "BTCUSDT",
                    "side": "SELL",
                    "type": "LIMIT",
                    "quantity": "1",
                    "price": "2",
                    "timeInForce": "GTC",
                },
            ]
        return [_sample_order(case.exchange)]
    if name in {"modifies"}:
        return [{"oid": 1, "order": {"a": 0, "b": True, "p": "100", "s": "1", "r": False}}]
    if name in {
        "orderId",
        "order_id",
        "ordId",
        "orderID",
        "clientOrderId",
        "clientOid",
        "clOrdID",
        "cloid",
        "txid",
    }:
        return "test-order-id"
    if name in {
        "oid",
        "twap_id",
        "positionId",
        "id",
        "page",
        "limit",
        "size",
        "qty",
        "quantity",
        "vol",
        "market_index",
        "client_order_index",
        "countdownTime",
        "frozenTimeInMilliseconds",
        "windowTimeInMilliseconds",
        "base_amount",
        "price",
        "order_index",
        "order_type",
        "time_in_force",
        "timestamp_ms",
        "fraction",
        "margin_mode",
        "direction",
        "tx_type",
        "usdc_amount",
    }:
        return 1
    if name in {"orderQty", "leverage", "lever", "ntli", "minutes"}:
        return 1
    if name in {"amount", "notional", "price", "px", "sz", "funds", "volume"}:
        return "1"
    if name in {"tx_info", "tx_infos", "tx_types"}:
        return "{}"
    if name in {"fromAccount", "toAccount"}:
        return "cash"
    if name in {"fromType"}:
        return "spot"
    if name in {"toType"}:
        return "usdt_futures"
    if name in {"orderIds", "cliOrdIds"}:
        return ["test-order-id"]
    if name in {"order_ids"}:
        return ["test-order-id"]
    if name in {"orderList", "orderIdList"}:
        return [{"orderId": "test-order-id"}]
    if name in {"from_", "to", "transId", "wdId"}:
        return "test-id"
    if name in {"fromAccountType", "toAccountType"}:
        return "SPOT"
    if name in {"kindType"}:
        return "FUTURE_SPOT"
    if name in {"stpMode"}:
        return "EXPIRE_TAKER"
    if name in {"multiAssetsMargin"}:
        return True
    if name in {"quantityUnit"}:
        return "BASE"
    if name in {"chaseOffset", "maxChaseOffset"}:
        return "1"
    if name in {"chaseOffsetType", "maxChaseOffsetType"}:
        return "ABSOLUTE"
    if name in {"strategyType"}:
        return "OTO"
    if name in {"strategyId", "clientStrategyId"}:
        return "test-strategy-id"
    if name in {"listenKey"}:
        return "test-listen-key"
    if name in {"pair"}:
        return "BTCUSDT"
    if name in {"external_oid", "externalOid"}:
        return "test-external-id"
    if name in {"chain", "addr", "dest", "toAddr"}:
        return "test"
    if name in {"amt"}:
        return "1"
    if name in {"startTime", "endTime", "start_time", "end_time", "begin", "end", "timestamp"}:
        return 1
    if name in {"interval", "bar", "binSize"}:
        return "1m"
    if name in {"contractType"}:
        return "flexible_futures"
    if name in {"filter"}:
        return {}
    if name in {"columns"}:
        return "symbol"
    from dcex._input_validation import endpoint_schema

    if (
        endpoint_schema(case.exchange, case.method_name)
        .get("properties", {})
        .get(name, {})
        .get("format")
        == "decimal"
    ):
        return "1"
    return "test"


def _required_kwargs(case: EndpointCase, method: Any) -> dict[str, Any]:
    signature = inspect.signature(method)
    kwargs: dict[str, Any] = {}
    for parameter in signature.parameters.values():
        if parameter.name == "self":
            continue
        if parameter.kind in {inspect.Parameter.VAR_POSITIONAL, inspect.Parameter.VAR_KEYWORD}:
            continue
        if parameter.default is inspect.Parameter.empty:
            kwargs[parameter.name] = _sample_value(case, parameter)
    return kwargs


def _case_kwargs(case: EndpointCase, method: Any) -> dict[str, Any]:
    kwargs = _required_kwargs(case, method)
    signature = inspect.signature(method)
    if "confirm" in signature.parameters:
        kwargs["confirm"] = True
    if "all_symbols" in signature.parameters and not kwargs.get("product_symbol"):
        kwargs["all_symbols"] = True
    if case.exchange == "backpack" and case.method_name == "vault_redeem":
        kwargs["all"] = True
    if case.exchange == "bybit" and case.method_name == "modify_api_key":
        kwargs["read_only"] = 1
    if case.exchange == "hyperliquid" and case.method_name == "transfer_vault_usd":
        kwargs["target_vault"] = "0x" + "22" * 20
    if case.exchange == "binance":
        if case.method_name in {
            "cancel_coin_futures_batch_orders",
            "set_coin_futures_cancel_countdown",
            "set_coin_futures_leverage",
            "set_coin_futures_margin_type",
        }:
            kwargs["product_symbol"] = "BTCUSD_PERP"
        if case.method_name == "set_coin_futures_cancel_countdown":
            kwargs["countdown_time"] = 10000
        if case.method_name == "set_coin_futures_leverage":
            kwargs["leverage"] = 2
        if case.method_name == "set_coin_futures_margin_type":
            kwargs["margin_type"] = "ISOLATED"
        if case.method_name in {"place_spot_sor_order", "test_spot_sor_order"}:
            kwargs["order_type"] = "MARKET"

    if case.exchange == "bybit" and case.method_name == "set_auto_add_margin":
        kwargs["enabled"] = True
    if case.exchange == "aster" and case.method_name in {
        "cancel_futures_order",
        "cancel_spot_order",
        "get_futures_open_order",
        "get_futures_order",
        "get_spot_open_order",
        "get_spot_order",
        "modify_futures_order",
    }:
        kwargs["orderId"] = 1
    if case.exchange == "binance" and case.method_name in {
        "cancel_futures_algo_order",
        "get_futures_algo_order",
    }:
        kwargs["algoId"] = 1
    if case.exchange == "okx" and case.method_name == "get_deposit_withdraw_status":
        kwargs.update(
            txId="test-transaction-id",
            ccy="USDT",
            to="test-address",
            chain="USDT-ERC20",
        )
    if case.exchange == "kraken" and case.method_name == "cancel_spot_order":
        kwargs["txid"] = "test-order-id"
    if case.exchange == "kraken" and case.method_name == "cancel_futures_order":
        kwargs["order_id"] = "test-order-id"
    if case.exchange == "bitget" and case.method_name in {"cancel_uta_order", "get_uta_order"}:
        kwargs["order_id"] = "test-order-id"
    if case.exchange == "bitget" and case.method_name == "borrow_crypto_loan":
        kwargs["loan_amount"] = "1"
    if case.exchange == "backpack" and case.method_name in {"cancel_order", "get_open_order"}:
        kwargs["orderId"] = "test-order-id"
    if case.exchange == "backpack" and case.method_name in {
        "accept_rfq_quote",
        "cancel_rfq",
    }:
        kwargs["rfq_id"] = "test-rfq-id"
    if case.exchange == "extended" and case.method_name == "place_order":
        kwargs["body"] = {"id": "signed-order", "market": "BTC-USD"}
    if case.exchange == "extended" and case.method_name == "get_candles":
        kwargs["limit"] = 50
    if case.exchange == "lighter" and case.method_name == "api_key_restrictions_message":
        kwargs.update(
            api_key_index=3,
            public_key="0x" + "ab" * 40,
            market_ids=[0],
            valid_until=1_800_000_000,
            timestamp=1_700_000_000,
        )
        return kwargs
    object_samples = {
        ("binance", "place_coin_futures_algo_order"): "fields",
        ("extended", "create_withdrawal_signed"): "body",
        ("hyperliquid", "borrow_lend_signed"): "action",
        ("hyperliquid", "send_to_evm_with_data_signed"): "action",
        ("kraken", "create_funding_withdrawal"): "body",
        ("kraken", "create_user_rfq"): "request",
        ("kraken", "simulate_futures_option_iv"): "request",
        ("kraken", "simulate_futures_portfolio"): "portfolio",
        ("okx", "trading_bot_signal_amend_tpsl"): "exit_setting_param",
    }
    if field := object_samples.get((case.exchange, case.method_name)):
        # This test checks forwarding to the fake transport. Business-valid
        # contents are covered by the real localhost endpoint tests.
        kwargs[field] = {}
    for name, value in list(kwargs.items()):
        if name not in signature.parameters:
            continue
        annotation = str(signature.parameters[name].annotation)
        if isinstance(value, str) and "dict[" in annotation:
            kwargs[name] = [{}] if "list[" in annotation else {}
        elif isinstance(value, str) and annotation.startswith("list["):
            kwargs[name] = ["fixture"] if annotation.startswith("list[str]") else [{}]
    if case.exchange == "bingx" and case.method_name in {
        "place_spot_batch_order",
        "place_swap_batch_order",
    }:
        field = "batch_orders" if "batch_orders" in signature.parameters else "data"
        kwargs[field] = [
            {
                "symbol": "BTC-USDT",
                "side": "BUY",
                "positionSide": "LONG",
                "type": "MARKET",
                "quantity": "1",
            }
        ]
    return kwargs


def _sample_okx_orders() -> dict[str, list[dict[str, str]]]:
    return {
        "data": [
            {
                "instId": "BTC-USDT-SWAP",
                "ordId": "test-order-id",
                "clOrdId": "test-client-order-id",
            }
        ]
    }


def _patch_sync_case(client: Any, case: EndpointCase) -> None:
    if case.exchange == "okx" and case.method_name == "cancel_all_orders":
        client.get_order_list = lambda *args, **kwargs: _sample_okx_orders()


def _patch_async_case(client: Any, case: EndpointCase) -> None:
    if case.exchange == "okx" and case.method_name == "cancel_all_orders":

        async def fake_get_order_list(
            *args: object, **kwargs: object
        ) -> dict[str, list[dict[str, str]]]:
            return _sample_okx_orders()

        client.get_order_list = fake_get_order_list


def _patch_hyperliquid_market(monkeypatch: pytest.MonkeyPatch) -> None:
    sync_trade = import_module("dcex.hyperliquid._trade_http")
    async_trade = import_module("dcex.async_support.hyperliquid._trade_http")
    if hasattr(sync_trade, "MarketHTTP"):
        monkeypatch.setattr(sync_trade, "MarketHTTP", FakeSyncHyperliquidMarket)
    if hasattr(async_trade, "MarketHTTP"):
        monkeypatch.setattr(async_trade, "MarketHTTP", FakeAsyncHyperliquidMarket)


def _patch_lighter_native_client(client: Any) -> None:
    if client.__class__.__module__.endswith(".lighter.client") and client._native_client is None:
        client._native_client = FakeSyncNativePublicClient([])


__all__ = [name for name in globals() if not name.startswith("__")]


def generated_method_members(cls):
    """Collect declared generated methods across business mixins only."""
    return {
        name: value
        for base in reversed(cls.__mro__)
        if base.__module__.startswith(cls.__module__ + ".")
        for name, value in vars(base).items()
        if not name.startswith("_") and callable(value)
    }
