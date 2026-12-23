"""Bybit P2P chat file upload backed by Rust; the other P2P routes are generated."""

import asyncio
import os
from typing import Any

from ..._native_http import native_json_response
from ...utils.errors import FailedRequestError
from ...utils.helpers import generate_timestamp
from ...utils.uploads import read_upload
from ._http_manager import HTTPManager


class P2PHTTP(HTTPManager):
    """Bybit P2P methods that are not schema-generated."""

    async def upload_p2p_chat_file(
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
        content, name = await asyncio.to_thread(
            read_upload, upload_file, filename, field="upload_file"
        )
        if self._native_client is None:
            raise RuntimeError("Bybit native client is required for private methods.")
        try:
            status, headers, body = await self._native_client.upload_p2p_chat_file_async(
                name, content
            )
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
