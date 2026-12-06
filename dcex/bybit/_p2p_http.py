"""Bybit P2P chat file upload backed by Rust; the other P2P routes are generated."""

import os
from pathlib import Path
from typing import Any

from .._native_http import native_json_response
from ..utils.errors import FailedRequestError
from ..utils.helpers import generate_timestamp
from ._http_manager import HTTPManager


def _chat_file(
    upload_file: bytes | str | os.PathLike[str], filename: str | None
) -> tuple[bytes, str]:
    """Read a path, or take bytes with their file name, for Upload Chat File."""
    if isinstance(upload_file, (bytes, bytearray, memoryview)):
        if not filename:
            raise ValueError("filename is required when upload_file is bytes")
        return bytes(upload_file), filename
    if isinstance(upload_file, (str, os.PathLike)):
        path = Path(upload_file)
        return path.read_bytes(), filename or path.name
    raise TypeError("upload_file must be a file path or bytes")


class P2PHTTP(HTTPManager):
    """Bybit P2P methods that are not schema-generated."""

    def upload_p2p_chat_file(
        self,
        *,
        upload_file: bytes | str | os.PathLike[str],
        filename: str | None = None,
    ) -> dict[str, Any]:
        """
        Upload Chat File. POST /v5/p2p/oss/upload_file.

        Sends a jpg, jpeg, png, pdf or mp4 file as multipart/form-data. upload_file is a path or
        the file's bytes; bytes need a filename, and its extension sets the part's content type.
        Send the returned url with send_p2p_chat_message and the matching contentType.
        Source: https://bybit-exchange.github.io/docs/p2p/chat/upload-chat-file

        Args:
            upload_file: Path of the file, or its content
            filename: File name sent with the content; a path's own name by default
        """
        content, name = _chat_file(upload_file, filename)
        if self._native_client is None:
            raise RuntimeError("Bybit native client is required for private methods.")
        try:
            status, headers, body = self._native_client.upload_p2p_chat_file(name, content)
        except RuntimeError as exc:
            status_code, resp_headers = self._exception_response_details(exc)
            raise FailedRequestError(
                request=f"BYBIT upload_p2p_chat_file | File: {name} ({len(content)} bytes)",
                message=str(exc),
                status_code=status_code,
                time=str(generate_timestamp(iso_format=True)),
                resp_headers=resp_headers,
                response_data=getattr(exc, "response_data", None),
            ) from exc
        response, data = native_json_response(status, headers, body)
        self._store_response_headers(response)
        return data
