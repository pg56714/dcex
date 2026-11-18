"""A partially successful OKX batch raises but keeps every item's result."""

from __future__ import annotations

import importlib
import json
import threading
from collections.abc import Iterator
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from typing import Any

import pytest

from dcex.utils.errors import FailedRequestError

PARTIAL = {
    "code": "2",
    "msg": "",
    "data": [
        {"clOrdId": "a", "ordId": "111", "tag": "", "sCode": "0", "sMsg": "Order placed"},
        {"clOrdId": "b", "ordId": "", "tag": "", "sCode": "51008", "sMsg": "Insufficient balance"},
    ],
}
ORDERS = [
    {
        "instId": "BTC-USDT-SWAP",
        "tdMode": "cross",
        "side": "buy",
        "ordType": "limit",
        "px": "10000",
        "sz": "1",
        "clOrdId": client_order_id,
    }
    for client_order_id in ("a", "b")
]
MESSAGE = "OKX API Error: [51008] Insufficient balance (1 of 2 batch items failed) (HTTP 200)"


class _Handler(BaseHTTPRequestHandler):
    def do_POST(self) -> None:  # noqa: N802
        self.rfile.read(int(self.headers.get("Content-Length", "0")))
        payload = json.dumps(PARTIAL).encode()
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.send_header("Content-Length", str(len(payload)))
        self.end_headers()
        self.wfile.write(payload)

    def log_message(self, *args: object) -> None:
        pass


@pytest.fixture
def base_url() -> Iterator[str]:
    """Serve the partial batch response on a local port."""
    server = ThreadingHTTPServer(("127.0.0.1", 0), _Handler)
    thread = threading.Thread(
        target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True
    )
    thread.start()
    host, port = server.server_address[:2]
    try:
        yield f"http://{host}:{port}"
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=10)


@pytest.mark.asyncio
@pytest.mark.parametrize("mode", ["sync", "async"])
async def test_partial_batch_error_keeps_the_placed_order(base_url: str, mode: str) -> None:
    """The error names the failed item and carries the placed order's ID."""
    module = importlib.import_module(
        ("dcex.async_support." if mode == "async" else "dcex.") + "okx.client"
    )
    client = module.Client(
        api_key="key",
        api_secret="secret",
        passphrase="pass",
        base_api=base_url,
        timeout=5,
        preload_product_table=False,
    )
    try:
        if mode == "async":
            await client.async_init()
        with pytest.raises(FailedRequestError) as raised:
            if mode == "async":
                await client.place_batch_orders(ORDERS)
            else:
                client.place_batch_orders(ORDERS)
    finally:
        if mode == "async":
            await client.close()
        else:
            client.close()
    assert raised.value.message == MESSAGE
    assert raised.value.status_code == 200
    items: Any = raised.value.response_data
    assert [item["ordId"] for item in items] == ["111", ""]
    assert [item["sCode"] for item in items] == ["0", "51008"]


@pytest.mark.parametrize(
    "module", ["dcex.okx._http_manager", "dcex.async_support.okx._http_manager"]
)
def test_python_request_path_reports_partial_batches_like_rust(module: str) -> None:
    """The Python request path builds the same message and keeps the same items."""
    from dcex.utils.errors import api_error_message

    failure = importlib.import_module(module)._okx_failure
    code, message, items = failure(PARTIAL)
    assert api_error_message("OKX", 200, code, message) == MESSAGE
    assert items == PARTIAL["data"]
    # A request that failed outright keeps its first failed item and no item list.
    code, message, items = failure(
        {"code": "1", "msg": "", "data": [{"sCode": "51008", "sMsg": "Insufficient balance"}]}
    )
    assert (code, message, items) == ("51008", "Insufficient balance", None)
