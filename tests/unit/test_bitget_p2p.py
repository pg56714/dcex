"""Bitget P2P: the multipart chat file upload and the chat request rules."""

import base64
import hashlib
import hmac
import inspect
from pathlib import Path
from typing import Any

import pytest

from tests.unit.native_http_helpers import _http_server, _raw_server

# The Upload Chat File response fields that Send Chat Message takes.
UPLOADED = {"code": "00000", "msg": "success", "data": {"fileType": "image", "filePath": "/a.png"}}
ORDER = "1328765432109876543"


async def _call(result: Any) -> Any:  # noqa: ANN401
    return await result if inspect.isawaitable(result) else result


async def _request(base: str, asynchronous: bool, method: str, **kwargs: Any) -> Any:  # noqa: ANN401
    from dcex.async_support.bitget.client import Client as AsyncClient
    from dcex.bitget.client import Client
    from tests.unit.test_bitget_endpoint_coverage import _client_kwargs

    client = (AsyncClient if asynchronous else Client)(**_client_kwargs(base))
    if asynchronous:
        await client.async_init()
    try:
        return await _call(getattr(client, method)(**kwargs))
    finally:
        await _call(client.close())


UPLOAD = "p2p_order_management_upload_chat_file"


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
async def test_chat_files_upload_with_their_order_id(asynchronous: bool, tmp_path: Path) -> None:
    from tests.unit.test_bitget_endpoint_coverage import _client_kwargs

    path = tmp_path / "slip.png"
    content = bytes(range(256))
    path.write_bytes(content)
    with _raw_server(UPLOADED) as (base, received):
        data = await _request(base, asynchronous, UPLOAD, order_id=ORDER, file=path)
        request = received.get(timeout=10)
    assert data == UPLOADED
    assert request["path"] == "/api/v3/p2p/upload-file"
    headers = request["headers"]
    assert headers["content-type"] == "multipart/form-data; boundary=boundary-for-file"
    assert request["body"] == (
        b"--boundary-for-file\r\n"
        b'Content-Disposition: form-data; name="orderId"\r\n\r\n'
        + ORDER.encode()
        + b"\r\n--boundary-for-file\r\n"
        b'Content-Disposition: form-data; name="file"; filename="slip.png"\r\n'
        b"Content-Type: image/png\r\n\r\n" + content + b"\r\n--boundary-for-file--\r\n"
    )
    secret = _client_kwargs(base)["api_secret"].encode()
    prehash = headers["access-timestamp"].encode() + b"POST/api/v3/p2p/upload-file"
    digest = hmac.new(secret, prehash + request["body"], hashlib.sha256).digest()
    assert headers["access-sign"] == base64.b64encode(digest).decode()


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize(
    ("method", "kwargs", "message"),
    [
        (UPLOAD, {"order_id": ORDER, "file": b"x"}, "filename is required"),
        (UPLOAD, {"order_id": ORDER, "file": b"x", "filename": "a.gif"}, "png, pdf or mp4"),
        (UPLOAD, {"order_id": "", "file": b"x", "filename": "a.png"}, "P2P order ID"),
        ("p2p_order_management_get_chat_list", {"limit": "51"}, "at most 50"),
        (
            "p2p_order_management_get_chat_list",
            {"start_time": "1", "end_time": str(31 * 86_400_000)},
            "at most 30 days",
        ),
        ("p2p_order_management_download_file", {"order_id": ORDER}, "msgId or paymentUrl"),
        (
            "p2p_order_management_send_chat_message",
            {"order_id": ORDER, "msg_type": "text"},
            "content is required",
        ),
        (
            "p2p_order_management_send_chat_message",
            {"order_id": ORDER, "msg_type": "text", "content": "x" * 1001},
            "1 to 1000 characters",
        ),
        (
            "p2p_order_management_send_chat_message",
            {"order_id": ORDER, "msg_type": "text", "content": "x", "client_request_id": "a-b"},
            "clientRequestId",
        ),
        ("margin_borrow_fixed_loan_get_orders", {"status": "repaid"}, "active, partiallyRepaid"),
        (
            "margin_borrow_fixed_loan_get_history_orders",
            {"status": "repaid,active"},
            "convertedToFloating",
        ),
        (
            "margin_borrow_fixed_loan_borrow",
            {"coin": "USDT", "amount": "1", "term": "7", "auto_to_floating": "true"},
            "yes, no",
        ),
    ],
)
async def test_documented_limits_are_checked_before_sending(
    asynchronous: bool, method: str, kwargs: dict[str, Any], message: str
) -> None:
    with _http_server(UPLOADED) as (base, received):
        with pytest.raises(ValueError, match=message):
            await _request(base, asynchronous, method, **kwargs)
        assert received.qsize() == 0
