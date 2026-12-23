"""Bitget P2P chat file upload backed by Rust; the other P2P routes are generated."""

import asyncio
import os
from typing import Any

from ..._native_http import native_json_response
from ...utils.errors import FailedRequestError
from ...utils.helpers import generate_timestamp
from ...utils.uploads import read_upload
from ._http_manager import HTTPManager


class P2PHTTP(HTTPManager):
    """Bitget P2P methods that are not schema-generated."""

    async def p2p_order_management_upload_chat_file(
        self,
        *,
        order_id: str,
        file: bytes | str | os.PathLike[str],
        filename: str | None = None,
    ) -> dict[str, Any]:
        """
        Upload Chat File. POST /api/v3/p2p/upload-file.

        Sends a jpg, jpeg, png or pdf file (at most 5 MB) or an mp4 video (at most 10 MB) as
        multipart/form-data. file is a path or the file's bytes; bytes need a filename, and its
        extension sets the part's content type. Send the returned fileType and filePath as
        msg_type and content with p2p_order_management_send_chat_message within 24 hours.
        Source: https://www.bitget.com/docs/catalog/p2p/order-management#upload-chat-file

        Args:
            order_id: P2P order whose chat gets the file
            file: Path of the file, or its content
            filename: File name sent with the content; a path's own name by default
        """
        content, name = await asyncio.to_thread(read_upload, file, filename, field="file")
        if self._native_client is None:
            raise RuntimeError("Bitget native client is required for private methods.")
        try:
            (
                status,
                headers,
                body,
            ) = await self._native_client.p2p_order_management_upload_chat_file_async(
                order_id, name, content
            )
        except RuntimeError as exc:
            status_code, resp_headers = self._exception_response_details(exc)
            raise FailedRequestError(
                request=(
                    "BITGET p2p_order_management_upload_chat_file | "
                    f"File: {name} ({len(content)} bytes)"
                ),
                message=str(exc),
                status_code=status_code,
                time=str(generate_timestamp(iso_format=True)),
                resp_headers=resp_headers,
                response_data=getattr(exc, "response_data", None),
            ) from exc
        response, data = native_json_response(status, headers, body)
        self._store_response_headers(response)
        return data
