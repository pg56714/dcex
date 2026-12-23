"""
The keys every Python wrapper sends to the native dispatcher, kept in a committed table.

Rust's ``wrapper_dispatch`` test replays the table against each exchange dispatcher and
fails when a key is rejected, so an allow-list can never silently drop a Python argument.
Regenerate the table after changing a wrapper with ``DCEX_WRITE_DISPATCH_KEYS=1``.
"""

from __future__ import annotations

import asyncio
import functools
import importlib
import inspect
import json
import os
import re
from decimal import Decimal
from pathlib import Path
from typing import Any

TABLE = Path(__file__).resolve().parents[2] / "crates/dcex/src/exchanges/python_dispatch_keys.json"
EXCHANGES = (
    "arcus",
    "aster",
    "backpack",
    "binance",
    "bingx",
    "bitget",
    "bybit",
    "extended",
    "hyperliquid",
    "kraken",
    "lighter",
    "okx",
    "ondo",
)
REQUESTS = {
    "public_request_json": "public",
    "public_request_json_async": "public",
    "private_request_json": "private",
    "private_request_json_async": "private",
}
# Wrappers that send no JSON request through the dispatcher: local signing helpers, and
# dedicated native calls (raw exports, SBE frames) that their own tests cover.
UNRECORDED = {
    "arcus": {"sign_websocket_request"},
    "aster": {"reserve_nonce"},
    "bingx": {"export_swap_income", "get_swap_position_share_image"},
    "bitget": {"p2p_order_management_upload_chat_file"},
    "bybit": {"upload_p2p_chat_file"},
    "kraken": {"retrieve_spot_export"},
    "lighter": {
        "api_key_restrictions_message",
        "change_api_key_message",
        "check_client",
        "create_auth_token",
        "sign_approve_integrator",
        "sign_burn_shares",
        "sign_cancel_all_orders",
        "sign_cancel_order",
        "sign_change_api_key_signed",
        "sign_create_grouped_orders",
        "sign_create_order",
        "sign_create_public_pool",
        "sign_create_sub_account",
        "sign_mint_shares",
        "sign_modify_order",
        "sign_stake_assets",
        "sign_transfer_l2_account",
        "sign_unstake_assets",
        "sign_update_account_asset_config",
        "sign_update_account_config",
        "sign_update_leverage",
        "sign_update_margin",
        "sign_update_public_pool",
        "sign_withdraw_l2",
    },
    "okx": {"get_sbe_orderbook"},
}


CALL_ERROR = re.compile(
    r"multiple values for|unexpected keyword argument|missing \d+ required|positional argument"
)


class _Recorder:
    """Stands in for the native client and records each dispatched request."""

    def __init__(self) -> None:
        self.calls: list[tuple[str, str, list[str]]] = []

    def __getattr__(self, attr: str) -> Any:  # noqa: ANN401
        def record(*args: Any) -> Any:  # noqa: ANN401
            side = REQUESTS.get(attr)
            if side and len(args) >= 2 and isinstance(args[1], list):
                self.calls.append((side, args[0], [key for key, _ in args[1]]))
            result = (200, {}, "{}")
            if attr.endswith("_async"):

                async def done() -> Any:  # noqa: ANN401
                    return result

                return done()
            return result

        return record


def _placeholder(parameter: inspect.Parameter) -> Any:  # noqa: ANN401
    annotation = str(parameter.annotation)
    if parameter.name == "signature":
        return {"r": "0x1", "s": "0x1", "v": 27}
    if parameter.name == "tx_info":
        return '{"a": 1}'
    if "list[str]" in annotation or "Sequence[str]" in annotation:
        return ["1"]
    if "bool" in annotation:
        return True
    if "int" in annotation:
        return 1
    if "Decimal" in annotation or "float" in annotation:
        return Decimal(1)
    if "list" in annotation or "Sequence" in annotation:
        return [{"a": "1"}]
    if "dict" in annotation or "Mapping" in annotation:
        return {"a": "1"}
    if parameter.name == "side":
        # Order wrappers parse the side before dispatching; "1" never reached the native call.
        return "buy"
    return "1"


def _dispatch(client: Any, label: str, name: str, kwargs: dict[str, Any]) -> list[Any]:  # noqa: ANN401
    recorder = _Recorder()
    client.__dict__["_native_client"] = recorder
    # Placeholder values may fail validation; only the dispatched keys matter here.
    # A call-signature TypeError is a broken wrapper (e.g. a keyword passed twice).
    try:
        result = getattr(client, name)(**kwargs)
        if inspect.isawaitable(result):
            asyncio.run(result)
    except TypeError as error:
        if CALL_ERROR.search(str(error)):
            raise AssertionError(f"{label}.{name}: {error}") from error
    except Exception:  # noqa: BLE001, S110
        pass
    return recorder.calls


def _record(module_name: str) -> tuple[dict[str, set[str]], set[str]]:
    """Return the dispatched keys per native method, and the wrappers that dispatched none."""
    cls = importlib.import_module(module_name).Client
    client = cls.__new__(cls)
    client.__dict__["api_key"] = "key"
    recorded: dict[str, set[str]] = {}
    silent: set[str] = set()
    for name, member in inspect.getmembers(cls, inspect.isfunction):
        if name.startswith("_") or name in {"close", "async_init"}:
            continue
        parameters = [
            parameter
            for parameter in list(inspect.signature(member).parameters.values())[1:]
            if parameter.kind not in {parameter.VAR_KEYWORD, parameter.VAR_POSITIONAL}
        ]
        kwargs = {parameter.name: _placeholder(parameter) for parameter in parameters}
        calls = _dispatch(client, module_name, name, kwargs)
        if not calls:
            # Placeholders can trip a wrapper's own checks (mutually exclusive arguments, JSON
            # fields): send the required arguments alone, then each optional one with them.
            required = {
                parameter.name: kwargs[parameter.name]
                for parameter in parameters
                if parameter.default is parameter.empty
            }
            calls = _dispatch(client, module_name, name, required)
            for parameter in parameters:
                if parameter.default is not parameter.empty:
                    single = {**required, parameter.name: kwargs[parameter.name]}
                    calls += _dispatch(client, module_name, name, single)
        if not calls:
            silent.add(name)
        for side, method, keys in calls:
            if re.fullmatch(r"[a-z][a-z0-9_]*", method):
                recorded.setdefault(f"{side} {method}", set()).update(keys)
    return recorded, silent


@functools.cache
def _collect() -> tuple[dict[str, dict[str, list[str]]], dict[str, set[str]]]:
    table: dict[str, dict[str, list[str]]] = {}
    silent: dict[str, set[str]] = {}
    for exchange in EXCHANGES:
        merged: dict[str, set[str]] = {}
        for module in (f"dcex.{exchange}.client", f"dcex.async_support.{exchange}.client"):
            entries, quiet = _record(module)
            for entry, keys in entries.items():
                merged.setdefault(entry, set()).update(keys)
            silent.setdefault(exchange, set()).update(quiet)
        table[exchange] = {entry: sorted(keys) for entry, keys in sorted(merged.items())}
    return table, silent


def _current() -> dict[str, dict[str, list[str]]]:
    return _collect()[0]


def _render(table: dict[str, dict[str, list[str]]]) -> str:
    """One line per dispatched method keeps the table reviewable in diffs."""
    exchanges = []
    for exchange, entries in table.items():
        lines = ",\n".join(
            f"  {json.dumps(entry)}: {json.dumps(keys)}" for entry, keys in entries.items()
        )
        exchanges.append(f" {json.dumps(exchange)}: {{\n{lines}\n }}")
    return "{\n" + ",\n".join(exchanges) + "\n}\n"


def test_dispatch_key_table_matches_the_python_wrappers() -> None:
    """The committed table lists exactly what the Python wrappers dispatch."""
    current = _current()
    if os.environ.get("DCEX_WRITE_DISPATCH_KEYS") == "1":
        rendered = _render(current)
        # Rewriting a current table with LF would show a CRLF checkout as modified.
        if not TABLE.exists() or TABLE.read_text(encoding="utf-8") != rendered:
            TABLE.write_text(rendered, encoding="utf-8", newline="\n")
    committed = json.loads(TABLE.read_text(encoding="utf-8"))
    assert committed == current, (
        "python_dispatch_keys.json is stale; rerun with DCEX_WRITE_DISPATCH_KEYS=1"
    )


def test_every_wrapper_is_recorded_or_listed() -> None:
    """A wrapper the recorder cannot drive would silently escape the Rust key replay."""
    silent = _collect()[1]
    assert silent == {exchange: UNRECORDED.get(exchange, set()) for exchange in EXCHANGES}
