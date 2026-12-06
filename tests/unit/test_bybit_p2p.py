"""Bybit P2P: the multipart chat file upload and the ret_code response envelope."""

import hashlib
import hmac
import inspect
import json
import queue
import threading
from collections.abc import Iterator
from contextlib import contextmanager
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from typing import Any

import pytest

from dcex.utils.errors import FailedRequestError
from tests.unit.native_http_helpers import _http_server
from tests.unit.test_bybit_endpoint_coverage import _native_client

# The Upload Chat File response example.
UPLOADED = {
    "result": {"uploadId": None, "type": "IMAGE", "url": "/fiat/p2p/oss/showObj/otc/a.png"},
    "token": None,
    "ret_code": 0,
    "ret_msg": "成功",
}
REJECTED = {"ret_code": 10001, "ret_msg": "params error", "result": None}


@contextmanager
def _raw_server(payload: dict[str, Any]) -> Iterator[tuple[str, "queue.Queue[dict[str, Any]]"]]:
    """Record each request's headers and raw body bytes."""
    received: queue.Queue[dict[str, Any]] = queue.Queue()

    class Handler(BaseHTTPRequestHandler):
        def do_POST(self) -> None:  # noqa: N802
            length = int(self.headers.get("Content-Length", "0"))
            received.put(
                {
                    "path": self.path,
                    "headers": {key.lower(): value for key, value in self.headers.items()},
                    "body": self.rfile.read(length),
                }
            )
            body = json.dumps(payload).encode()
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, _format: str, *_args: object) -> None:
            return

    server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    thread = threading.Thread(
        target=server.serve_forever, kwargs={"poll_interval": 0.01}, daemon=True
    )
    thread.start()
    try:
        host, port = server.server_address
        yield f"http://{host}:{port}", received
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=5)


async def _client(base: str, asynchronous: bool) -> Any:  # noqa: ANN401
    from dcex.async_support.bybit.client import Client as AsyncClient
    from dcex.bybit.client import Client

    client = (AsyncClient if asynchronous else Client)(
        api_key="api-key",
        api_secret="api-secret",
        sync_server_time=False,
        preload_product_table=False,
    )
    if asynchronous:
        await client.async_init()
    client._native_client = _native_client(base)
    return client


async def _call(result: Any) -> Any:  # noqa: ANN401
    return await result if inspect.isawaitable(result) else result


async def _upload(base: str, asynchronous: bool, **kwargs: Any) -> Any:  # noqa: ANN401
    client = await _client(base, asynchronous)
    try:
        return await _call(client.upload_p2p_chat_file(**kwargs))
    finally:
        await _call(client.close())


def _signature(request: dict[str, Any]) -> str:
    """pybit's _auth_binary: timestamp, API key and receive window, then the body bytes."""
    headers = request["headers"]
    prefix = headers["x-bapi-timestamp"] + "api-key" + headers["x-bapi-recv-window"]
    return hmac.new(b"api-secret", prefix.encode() + request["body"], hashlib.sha256).hexdigest()


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_chat_files_upload_as_the_official_multipart_example(
    asynchronous: bool, tmp_path: Path
) -> None:
    path = tmp_path / "grub.png"
    path.write_bytes(b"PNG-bytes")
    with _raw_server(UPLOADED) as (base, received):
        data = await _upload(base, asynchronous, upload_file=path)
        request = received.get(timeout=10)
    assert data == UPLOADED
    assert request["path"] == "/v5/p2p/oss/upload_file"
    assert request["headers"]["content-type"] == "multipart/form-data; boundary=boundary-for-file"
    assert request["body"] == (
        b"--boundary-for-file\r\n"
        b'Content-Disposition: form-data; name="upload_file"; filename="grub.png"\r\n'
        b"Content-Type: image/png\r\n\r\nPNG-bytes\r\n--boundary-for-file--\r\n"
    )
    assert request["headers"]["x-bapi-api-key"] == "api-key"
    assert request["headers"]["x-bapi-sign"] == _signature(request)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_binary_chat_files_are_signed_byte_for_byte(asynchronous: bool) -> None:
    content = bytes(range(256)) * 4
    with _raw_server(UPLOADED) as (base, received):
        await _upload(base, asynchronous, upload_file=content, filename="scan.PDF")
        request = received.get(timeout=10)
    assert request["body"].endswith(
        b"Content-Type: application/pdf\r\n\r\n" + content + b"\r\n--boundary-for-file--\r\n"
    )
    assert request["headers"]["x-bapi-sign"] == _signature(request)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_chat_files_need_a_documented_type_and_a_name(asynchronous: bool) -> None:
    with pytest.raises(ValueError, match="filename is required"):
        await _upload("http://127.0.0.1:1", asynchronous, upload_file=b"x")
    with pytest.raises(ValueError, match="jpg, jpeg, png, pdf or mp4"):
        await _upload("http://127.0.0.1:1", asynchronous, upload_file=b"x", filename="a.gif")
    with pytest.raises(TypeError, match="file path or bytes"):
        await _upload("http://127.0.0.1:1", asynchronous, upload_file=1)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_p2p_ret_code_errors_raise(asynchronous: bool) -> None:
    """P2P routes answer with ret_code and ret_msg; a non-zero code is an error."""
    with _http_server(REJECTED) as (base, received):
        client = await _client(base, asynchronous)
        try:
            with pytest.raises(FailedRequestError, match=r"\[10001\] params error"):
                await _call(client.get_p2p_ad_detail(item_id="1898988222063644672"))
        finally:
            await _call(client.close())
        request = received.get(timeout=10)
    assert request["path"] == "/v5/p2p/item/info"
    with _raw_server(REJECTED) as (base, _received):
        with pytest.raises(FailedRequestError, match=r"\[10001\] params error"):
            await _upload(base, asynchronous, upload_file=b"x", filename="a.png")
