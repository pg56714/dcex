"""Refreshing product tables: what is fetched, what is kept and what clients see."""
# ruff: noqa: D103

import asyncio
import threading
import time
from collections.abc import Iterator

import pytest

from dcex import _native
from dcex.async_support.product_table.manager import ProductTableManager as AsyncManager
from dcex.product_table.manager import ProductTableError, ProductTableManager
from dcex.ws import bybit as bybit_ws

type Call = tuple[str | None, tuple[str, ...] | None]


def row(exchange: str, symbol: str) -> dict[str, str]:
    return {
        "exchange": exchange,
        "exchange_symbol": symbol.replace("-", "").removesuffix("SWAP"),
        "product_symbol": symbol,
        "product_type": "swap",
        "exchange_type": "linear",
        "base_currency": symbol.split("-")[0],
        "quote_currency": "USDT",
        "price_precision": "0.1",
        "size_precision": "0.1",
        "min_size": "0.1",
        "min_notional": "5",
        "size_per_contract": "1",
    }


class Exchanges:
    """Stands in for the exchanges: the listed rows and every download made."""

    def __init__(self) -> None:
        self.listed = {
            "binance": [row("binance", "BTC-USDT-SWAP"), row("binance_coinm", "BTC-USD-SWAP")],
            "bybit": [row("bybit", "BTC-USDT-SWAP")],
            "hyperliquid": [row("hyperliquid", "BTC-USDC-SWAP")],
        }
        self.calls: list[Call] = []
        self.delay = 0.0

    def table(self, name: str | None, perp_dexs: list[str] | None) -> _native.ProductTable:
        self.calls.append((name, None if perp_dexs is None else tuple(perp_dexs)))
        names = list(self.listed) if name is None else [name]
        return _native.ProductTable([item for each in names for item in self.listed[each]])

    def fetch(
        self, name: str | None = None, perp_dexs: list[str] | None = None
    ) -> _native.ProductTable:
        time.sleep(self.delay)
        return self.table(name, perp_dexs)

    async def fetch_async(
        self, name: str | None = None, perp_dexs: list[str] | None = None
    ) -> _native.ProductTable:
        await asyncio.sleep(self.delay)
        return self.table(name, perp_dexs)


@pytest.fixture
def exchanges(monkeypatch: pytest.MonkeyPatch) -> Iterator[Exchanges]:
    fake = Exchanges()
    monkeypatch.setattr(_native, "fetch_product_table", fake.fetch)
    monkeypatch.setattr(_native, "fetch_product_table_async", fake.fetch_async)
    monkeypatch.setattr(ProductTableManager, "_instance", {})
    monkeypatch.setattr(AsyncManager, "_instance", {})
    yield fake


def held(manager: ProductTableManager | AsyncManager) -> set[tuple[str, str]]:
    return {(item["exchange"], item["product_symbol"]) for item in manager.rows()}


def test_concurrent_first_calls_share_one_download(exchanges: Exchanges) -> None:
    exchanges.delay = 0.1
    found: list[ProductTableManager] = []
    threads = [
        threading.Thread(target=lambda: found.append(ProductTableManager.get_instance("bybit")))
        for _ in range(8)
    ]
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert exchanges.calls == [("bybit", None)]
    assert len(found) == 8 and len({id(manager) for manager in found}) == 1


def test_concurrent_first_async_calls_share_one_download(exchanges: Exchanges) -> None:
    exchanges.delay = 0.05

    async def main() -> list[AsyncManager]:
        return await asyncio.gather(*(AsyncManager.get_instance("bybit") for _ in range(8)))

    found = asyncio.run(main())
    assert exchanges.calls == [("bybit", None)]
    assert len({id(manager) for manager in found}) == 1
    # Another event loop, with a table of its own to load, has its own lock.
    AsyncManager._instance.clear()
    asyncio.run(main())
    assert len(exchanges.calls) == 2


def test_a_failed_first_download_is_tried_again(exchanges: Exchanges) -> None:
    listed = exchanges.listed.pop("bybit")
    exchanges.listed["bybit"] = []
    with pytest.raises(ProductTableError, match="Failed to fetch"):
        ProductTableManager.get_instance("bybit")
    with pytest.raises(ProductTableError, match="Failed to fetch"):
        asyncio.run(AsyncManager.get_instance("bybit"))
    exchanges.listed["bybit"] = listed
    assert ProductTableManager.get_instance("bybit").rows()
    assert asyncio.run(AsyncManager.get_instance("bybit")).rows()


def refresh(
    manager: ProductTableManager | AsyncManager,
    exchange_name: str | None = None,
    perp_dexs: list[str] | None = None,
) -> None:
    if isinstance(manager, AsyncManager):
        asyncio.run(manager.refresh(exchange_name, perp_dexs))
    else:
        manager.refresh(exchange_name, perp_dexs)


def load(
    kind: str, exchange_name: str | None = None, perp_dexs: list[str] | None = None
) -> ProductTableManager | AsyncManager:
    if kind == "async":
        return asyncio.run(AsyncManager.get_instance(exchange_name, perp_dexs))
    return ProductTableManager.get_instance(exchange_name, perp_dexs)


@pytest.mark.parametrize("kind", ["sync", "async"])
def test_a_refresh_loads_what_the_table_holds(exchanges: Exchanges, kind: str) -> None:
    table = load(kind, "bybit")
    refresh(table)
    refresh(table, "bybit")
    assert exchanges.calls == [("bybit", None)] * 3
    before = held(table)
    with pytest.raises(ProductTableError, match="holds bybit only"):
        refresh(table, "binance")
    assert held(table) == before and len(exchanges.calls) == 3

    chosen = load(kind, "hyperliquid", ["xyz"])
    refresh(chosen)
    refresh(chosen, perp_dexs=["abc"])
    refresh(chosen)
    assert [dexs for _, dexs in exchanges.calls[3:]] == [("xyz",), ("xyz",), ("abc",), ("abc",)]


@pytest.mark.parametrize("kind", ["sync", "async"])
def test_one_exchange_of_a_full_table_is_refreshed(exchanges: Exchanges, kind: str) -> None:
    table = load(kind)
    exchanges.listed["binance"] = [row("binance", "NEW-USDT-SWAP")]
    exchanges.listed["bybit"] = [row("bybit", "NEW-USDT-SWAP")]
    refresh(table, "binance")
    # The coin-margined rows did not load this time, so they stay; Bybit was not asked for.
    assert held(table) == {
        ("binance", "NEW-USDT-SWAP"),
        ("binance_coinm", "BTC-USD-SWAP"),
        ("bybit", "BTC-USDT-SWAP"),
        ("hyperliquid", "BTC-USDC-SWAP"),
    }
    # An exchange that does not answer a full refresh keeps its rows.
    del exchanges.listed["binance"]
    refresh(table)
    assert held(table) == {
        ("binance", "NEW-USDT-SWAP"),
        ("binance_coinm", "BTC-USD-SWAP"),
        ("bybit", "NEW-USDT-SWAP"),
        ("hyperliquid", "BTC-USDC-SWAP"),
    }
    assert [name for name, _ in exchanges.calls] == [None, "binance", None]


@pytest.mark.parametrize("kind", ["sync", "async"])
def test_a_refresh_keeps_a_network_that_did_not_answer(exchanges: Exchanges, kind: str) -> None:
    robinhood = row("lighter_robinhood", "BTC-USDC-SWAP")
    exchanges.listed["lighter"] = [row("lighter", "BTC-USDC-SWAP"), robinhood]
    table = load(kind, "lighter")
    exchanges.listed["lighter"] = [row("lighter", "NEW-USDC-SWAP")]
    refresh(table)
    assert held(table) == {
        ("lighter", "NEW-USDC-SWAP"),
        ("lighter_robinhood", "BTC-USDC-SWAP"),
    }


@pytest.mark.parametrize("kind", ["sync", "async"])
def test_a_failed_refresh_keeps_the_table(exchanges: Exchanges, kind: str) -> None:
    table = load(kind, "bybit")
    before = held(table)
    exchanges.listed["bybit"] = []
    with pytest.raises(ProductTableError, match="Failed to fetch"):
        refresh(table)
    assert held(table) == before
    assert table.get_exchange_symbol("bybit", "BTC-USDT-SWAP") == "BTCUSDT"


@pytest.mark.parametrize("kind", ["sync", "async"])
def test_clients_see_a_refresh_and_loaded_rows_stay(exchanges: Exchanges, kind: str) -> None:
    table = load(kind, "bybit")
    # Nothing listens here: a symbol the table knows fails on the connection instead.
    client = _native.BybitHttpClient(timeout=2, base_url="http://127.0.0.1:9")
    client.set_product_table(table._native_table)
    params = [("category", "linear"), ("symbol", "NEW-USDT-SWAP")]

    def error() -> str:
        with pytest.raises((RuntimeError, ValueError)) as caught:
            client.public_request_json("get_tickers", params)
        return str(caught.value)

    assert "NEW-USDT-SWAP" in error()
    loaded = table.product_table
    exchanges.listed["bybit"].append(row("bybit", "NEW-USDT-SWAP"))
    refresh(table)
    assert "NEW-USDT-SWAP" not in error()
    assert loaded.height == 1 and table.product_table.height == 2


def test_websocket_clients_take_a_manager_or_a_table(
    exchanges: Exchanges, monkeypatch: pytest.MonkeyPatch
) -> None:
    class Native:
        def set_product_table(self, table: object) -> None:
            self.table = table

    client = bybit_ws.PublicClient()
    native = Native()
    monkeypatch.setattr(client, "_native_client", native)
    manager = ProductTableManager.get_instance("bybit")
    client.set_product_table(manager)
    assert native.table is manager._native_table
    client.set_product_table(manager.product_table)
    assert native.table is manager.product_table
