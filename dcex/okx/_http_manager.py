import json
import logging
from dataclasses import dataclass, field
from typing import Any, cast

from dcex._input_codec import normalize_params

from .._native_http import NativeResponse, load_native, native_body_text, request_native_json
from ..base.http_manager import BaseHTTPManager
from ..product_table.manager import ProductTableManager
from ..utils.common import Common
from ..utils.errors import FailedRequestError, api_error_from_body, api_error_message
from ..utils.helpers import generate_timestamp

_native = load_native()


def parse_params_to_str(query: dict[str, Any]) -> str:
    """
    Convert query parameters dictionary to URL query string.

    Args:
        query: Dictionary of query parameters

    Returns:
        URL query string (e.g., "?param1=value1&param2=value2"), or empty
        string when *query* is empty.
    """
    parts = [f"{key}={value}" for key, value in query.items() if value != ""]
    if not parts:
        return ""
    return "?" + "&".join(parts)


# OKX's top-level code for a batch in which some items succeeded and others failed.
_PARTIAL_SUCCESS = "2"


def _item_succeeded(item: object) -> bool:
    return isinstance(item, dict) and str(item.get("sCode")) == "0"


def _okx_error_details(data: dict[str, Any]) -> tuple[str, str]:
    api_code = str(data.get("code"))
    error_message = str(data.get("msg") or "")
    rows = data.get("data")
    # Each item of a batch carries its own result. The first item that did not succeed
    # explains the error; an earlier one may have succeeded with sCode "0".
    failed = next(
        (row for row in rows if not _item_succeeded(row)) if isinstance(rows, list) else iter(()),
        None,
    )
    if isinstance(failed, dict):
        api_code = str(failed.get("sCode") or api_code)
        error_message = str(failed.get("sMsg") or error_message)
    return api_code, error_message


def _okx_failure(data: dict[str, Any]) -> tuple[str, str, Any]:
    """Return the error code, message and, for a partial batch, every item's result."""
    api_code, error_message = _okx_error_details(data)
    if str(data.get("code")) != _PARTIAL_SUCCESS:
        return api_code, error_message, None
    # Keep every item's result: the caller must see which orders went through rather
    # than send the whole batch again.
    items = data.get("data")
    rows = items if isinstance(items, list) else []
    failed = sum(1 for row in rows if not _item_succeeded(row))
    return (
        api_code,
        f"{error_message} ({failed} of {len(rows)} batch items failed)",
        items,
    )


@dataclass
class HTTPManager(BaseHTTPManager):
    """
    HTTP manager for OKX API requests with authentication and error handling.

    This class handles all HTTP communication with the OKX API, including
    signature generation, request formatting, and error handling.

    Attributes:
        api_key: OKX API key for authentication
        api_secret: OKX API secret for signature generation
        passphrase: OKX API passphrase
        flag: Simulated trading flag ("0" for live, "1" for simulated)
        base_api: Base URL for OKX API
        timeout: Request timeout in seconds
        logger: Logger instance for debugging
        ptm: Product table manager instance
        preload_product_table: Whether to preload product table
    """

    EXCHANGE = Common.OKX

    api_key: str | None = field(default=None, repr=False)
    api_secret: str | None = field(default=None, repr=False)
    passphrase: str | None = field(default=None, repr=False)
    flag: str = field(default="0")
    base_api: str = field(default="https://openapi.okx.com")
    timeout: int = field(default=10)
    logger: logging.Logger | None = field(default=None)
    ptm: ProductTableManager = field(init=False, repr=False, compare=False)
    preload_product_table: bool = field(default=True)
    _native_client: Any | None = field(default=None, init=False, repr=False)

    def __post_init__(self) -> None:
        """
        Initialize the HTTP manager after dataclass creation.

        Sets up logger and optionally preloads the product table.
        """
        self._logger = self._setup_logger(self.logger)
        native_client_type = _native.OkxHttpClient
        self._native_client = native_client_type(
            api_key=self.api_key,
            api_secret=self.api_secret,
            passphrase=self.passphrase,
            flag=self.flag,
            timeout=self.timeout,
            base_url=self.base_api,
        )

        if self.preload_product_table:
            self.ptm = ProductTableManager.get_instance(Common.OKX)
            if self._native_client is not None:
                self._native_client.set_product_table(self.ptm._native_table)

    def _uses_native_transport(self) -> bool:
        if self._native_client is None:
            raise RuntimeError(
                "The dcex native extension is required; Python HTTP fallback has been removed."
            )
        return True

    def _native_private(
        self,
        method_name: str,
        params: list[tuple[str, str]],
    ) -> Any:  # noqa: ANN401
        """Call a Rust-backed OKX private method and decode its JSON body."""
        if self._native_client is None:
            raise RuntimeError("OKX native client is required for private methods.")
        try:
            response, data = request_native_json(
                self._native_client,
                "private_request",
                method_name,
                params,
            )
        except RuntimeError as exc:
            status_code, resp_headers = self._exception_response_details(exc)
            raise FailedRequestError(
                request=f"OKX {method_name} | Params: {params}",
                message=str(exc),
                status_code=status_code,
                time=str(generate_timestamp(iso_format=True)),
                resp_headers=resp_headers,
                response_data=getattr(exc, "response_data", None),
            ) from exc
        self._store_response_headers(response)
        return data

    @staticmethod
    def _native_params(**kwargs: object) -> list[tuple[str, str]]:
        """Convert optional Python arguments into native string pairs."""
        kwargs = normalize_params(kwargs)
        params: list[tuple[str, str]] = []
        for key, value in kwargs.items():
            if value is None:
                continue
            enum_value = getattr(value, "value", None)
            if enum_value is not None:
                value = enum_value
            if isinstance(value, bool):
                value = str(value).lower()
            elif isinstance(value, (list, dict)):
                value = json.dumps(value, separators=(",", ":"))
            params.append((key, str(value)))
        return params

    def _request(
        self,
        method: str,
        path: str,
        query: dict[str, Any] | list[dict[str, Any]] | None = None,
        signed: bool = True,
    ) -> dict[str, Any]:
        """
        Make HTTP request to OKX API with optional authentication.

        Args:
            method: HTTP method (GET, POST)
            path: API endpoint path
            query: Query parameters for GET requests or body for POST requests
            signed: Whether to include authentication headers

        Returns:
            JSON response data from the API

        Raises:
            ValueError: If signed request lacks required credentials
            FailedRequestError: If API returns error or HTTP request fails
        """
        if query is None:
            query = {}

        method_upper = method.upper()
        if method_upper not in {"GET", "POST"}:
            raise ValueError(f"Unsupported HTTP method: {method}")
        self._uses_native_transport()
        request_path = path
        if method_upper == "GET":
            if isinstance(query, dict):
                request_path += parse_params_to_str(query)
            else:
                # For GET requests with list query, convert to empty dict
                request_path += parse_params_to_str({})

        timestamp = generate_timestamp(iso_format=True)
        body = query if method_upper == "POST" else ""
        body_str = (
            json.dumps(body, separators=(",", ":")) if isinstance(body, (dict, list)) else body
        )

        if signed:
            if not (self.api_key and self.api_secret and self.passphrase):
                raise ValueError("Signed request requires API Key and Secret and Passphrase.")

        url = self.base_api + request_path
        self._log_request(method, url)

        try:
            params = (
                [(key, str(value)) for key, value in query.items()]
                if method_upper == "GET" and isinstance(query, dict)
                else []
            )
            status, response_headers, response_body = cast(
                Any,
                self._native_client,
            ).request_raw_json(
                method,
                path,
                params,
                body_str.encode() if method_upper == "POST" else None,
                signed,
            )
            response = NativeResponse(status, dict(response_headers))
        except RuntimeError as e:
            status_code, resp_headers = self._exception_response_details(e)
            raise FailedRequestError(
                request=f"{method_upper} {url} | Body: {query}",
                message=str(e),
                status_code=status_code,
                time=str(timestamp),
                resp_headers=resp_headers,
            ) from e
        else:
            self._store_response_headers(response)
            data = response_body
            if not isinstance(data, dict):
                raise FailedRequestError(
                    request=f"{method_upper} {url} | Body: {query}",
                    message=api_error_message(
                        "OKX",
                        response.status_code,
                        None,
                        f"Unexpected response type: {type(data).__name__}",
                    ),
                    status_code=response.status_code,
                    time=str(timestamp),
                    resp_headers=dict(response.headers),
                )

            if data.get("code", "0") != "0":
                api_code, error_message, items = _okx_failure(data)
                self._log_failed_request(
                    api_error_message("OKX", response.status_code, api_code, error_message),
                    api_code,
                )
                raise FailedRequestError(
                    request=f"{method_upper} {url} | Body: {query}",
                    message=api_error_message("OKX", response.status_code, api_code, error_message),
                    status_code=response.status_code,
                    time=str(timestamp),
                    resp_headers=dict(response.headers),
                    response_data=items,
                )

            if not response.status_code // 100 == 2:
                raise FailedRequestError(
                    request=f"{method_upper} {url} | Body: {query}",
                    message=api_error_from_body(
                        "OKX", response.status_code, native_body_text(data)
                    ),
                    status_code=response.status_code,
                    time=str(timestamp),
                    resp_headers=dict(response.headers),
                )
            return data

    def close(self) -> None:
        """Release native HTTP resources held by the Rust extension."""
        self._native_client = None
