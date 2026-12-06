"""Generate BingX business REST wrappers from committed official request tables."""

import json
from pathlib import Path
from typing import Any

from scripts.build_bitget_wrappers import snake
from scripts.generation import run
from scripts.wrapper_codegen import write_python_wrappers, write_rust_wrappers, write_schemas

ROOT = Path(__file__).resolve().parents[1]


def operation_name(op: dict[str, Any]) -> str:
    """Keep the API version explicit when it is a distinct route."""
    return snake(
        op["method"] + "_" + op["path"].removeprefix("/openApi/").lstrip("/").replace("/", "_")
    )


def field_kind(field: dict[str, Any]) -> str:
    """Map documented wire types, preserving financial decimals as strings."""
    value = field["type"].lower()
    if value in {"long", "int", "int64", "integer", "int32"}:
        return "int"
    if value in {"float64", "float", "double", "decimal"}:
        return "decimal"
    if value in {"array", "list"}:
        return "array"
    if value in {"boolean", "bool"}:
        return "bool"
    return "str"


# Absent live: BingX answers 100400 "this api is not exist" (currentTrack since 2026-10-05).
# The change log of 2026-05-28 lists closeTrackOrder as offline (route checked 2026-12-06).
UNAVAILABLE_PATHS = {
    "/openApi/copyTrading/v1/swap/trace/currentTrack",
    "/openApi/copyTrading/v1/swap/trace/closeTrackOrder",
}
# Routes the hand-written methods already send (with product_symbol mapping).
HAND_WRITTEN_PATHS = {
    *(
        f"/openApi/spot/v2/quote/{route}"
        for route in (
            "price",
            "bookTicker",
            "depth",
            "historicalTrades",
            "klines",
            "ticker",
            "historicalKlines",
        )
    ),
    "/openApi/cswap/v2/trade/order",
    "/openApi/cswap/v1/trade/allOpenOrders",
    # Answers with PNG bytes rather than JSON.
    "/openApi/swap/v1/user/positionShareImage",
}
# Documented as optional but required live (100400 "Missing required parameter", 2026-10-05).
REQUIRED_LIVE = {
    "/openApi/agent/v1/asset/partnerData": {"startTime", "endTime", "pageIndex", "pageSize"}
}


def main() -> None:
    """Regenerate both Python clients and the native wrapper metadata."""
    operations = json.loads(
        (ROOT / "docs/official-endpoint-inventory/sources/bingx-operations.json").read_text(
            encoding="utf-8"
        )
    )
    specs = []
    for op in operations:
        if op["path"] in UNAVAILABLE_PATHS | HAND_WRITTEN_PATHS:
            continue
        fields = [
            {**f, "kind": field_kind(f)} for f in op["parameters"] if f["name"] != "timestamp"
        ]
        for field in fields:
            if field["name"] in REQUIRED_LIVE.get(op["path"], ()):
                field["required"] = True
        if op["path"].startswith("/api/lindorm/"):
            fields += [
                {"name": name, "kind": "str", "required": True}
                for name in ("access_token", "proxy_user")
            ]
        specs.append(
            {
                "name": operation_name(op),
                "method": op["method"],
                "path": op["path"],
                "signed": op["signed"],
                "fields": fields,
                "source": op["official_source"],
                "summary": op["title"],
                "scoped": op["path"].endswith("/allOpenOrders"),
            }
        )
    write_schemas("bingx", specs)
    groups = {True: [], False: []}
    for spec in specs:
        params = ", ".join(
            snake(f["name"]) + " => " + json.dumps(f["name"])
            for f in spec["fields"]
            if f["required"]
        )
        groups[spec["signed"]].append(f"        {spec['name']}({params}),")
    write_rust_wrappers(
        "bingx",
        "use super::BingxClient;\n"
        "crate::exchanges::impl_exchange_method_wrappers! {\n"
        "    @extend; BingxClient;\n"
        "    public [\n"
        + "\n".join(groups[False])
        + "\n    ];\n    private [\n"
        + "\n".join(groups[True])
        + "\n    ];\n}\n",
    )
    for asynchronous in [False, True]:
        lines = [
            '"""Additional BingX endpoints from the official request tables."""',
            "from typing import Any",
            "from dcex._operation_guards import require_scope",
            "from ._market_http import MarketHTTP",
            "",
            "class GeneratedMethods(MarketHTTP):",
            '    """Versioned market, copy-trading, agent and dual-currency methods."""',
        ]
        for spec in specs:
            fields = sorted(spec["fields"], key=lambda f: not f["required"])
            args = []
            for f in fields:
                annotation = {
                    "int": "int",
                    "bool": "bool",
                    "array": "list[Any]",
                    "str": "str",
                    "decimal": "str",
                }[f["kind"]]
                args.append(
                    snake(f["name"])
                    + ": "
                    + annotation
                    + ("" if f["required"] else " | None = None")
                )
            if spec["scoped"]:
                args.append("all_symbols: bool = False")
            lines += [
                "",
                "    "
                + ("async " if asynchronous else "")
                + "def "
                + spec["name"]
                + "(self"
                + (", *, " + ", ".join(args) if args else "")
                + ") -> Any:  # noqa: ANN401",
                '        """' + spec["summary"] + ".",
                "",
                "        Use native BingX symbols. Decimal fields are strings to "
                "preserve precision.",
                "        Source: " + spec["source"],
                '        """',
            ]
            if spec["scoped"]:
                lines.append("        require_scope(symbol, all_symbols)")
            values = ", ".join(json.dumps(f["name"]) + ": " + snake(f["name"]) for f in fields)
            if spec["scoped"]:
                values += ', "all_symbols": all_symbols'
            lines.append(
                "        return "
                + ("await " if asynchronous else "")
                + f"self._native_{('private' if spec['signed'] else 'public')}"
                + f"({spec['name']!r}, self._native_params(**{{{values}}}))"
            )
        write_python_wrappers("bingx", asynchronous, "\n".join(lines) + "\n")
    print(f"Generated {len(specs)} endpoints.")


if __name__ == "__main__":
    raise SystemExit(run(main))
