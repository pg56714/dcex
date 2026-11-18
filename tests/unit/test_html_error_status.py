"""An HTML error page from an exchange's gateway is reported as its HTTP status."""

from __future__ import annotations

import importlib
import inspect

import pytest

from dcex.utils.errors import FailedRequestError


@pytest.mark.asyncio
@pytest.mark.parametrize("mode", ["sync", "async"])
async def test_an_html_outage_page_keeps_its_http_status(mode: str) -> None:
    """A gateway's HTML 502 page reports HTTP 502, not a JSON decode failure."""
    import threading
    from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

    page = b"<html><body><h1>502 Bad Gateway</h1></body></html>"

    class Handler(BaseHTTPRequestHandler):
        def do_POST(self) -> None:  # noqa: N802
            self.rfile.read(int(self.headers.get("Content-Length", "0")))
            self.send_response(502)
            self.send_header("Content-Type", "text/html")
            self.send_header("Content-Length", str(len(page)))
            self.end_headers()
            self.wfile.write(page)

        def log_message(self, *args: object) -> None:
            pass

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.01})
    thread.start()
    prefix = "dcex.async_support." if mode == "async" else "dcex."
    client = importlib.import_module(prefix + "okx.client").Client(
        api_key="key",
        api_secret="secret",
        passphrase="pass",
        base_api=f"http://127.0.0.1:{server.server_address[1]}",
        timeout=5,
        preload_product_table=False,
    )
    orders = [{"instId": "BTC-USDT-SWAP", "ordId": "1"}]
    try:
        if mode == "async":
            await client.async_init()
        with pytest.raises(FailedRequestError) as raised:
            result = client.cancel_batch_orders(orders)
            if inspect.isawaitable(result):
                await result
    finally:
        closed = client.close()
        if inspect.isawaitable(closed):
            await closed
        server.shutdown()
        server.server_close()
        thread.join(timeout=10)
    assert raised.value.status_code == 502
    assert raised.value.message.startswith("OKX API Error: [HTTP 502] <html>")
