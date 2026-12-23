"""Bitget async client module."""
# pylint: disable=unused-argument

from typing import Any, Self

from ._account_http import AccountHTTP
from ._earn_http import EarnHTTP
from ._generated import GeneratedHTTP
from ._p2p_http import P2PHTTP
from ._trade_http import TradeHTTP


class Client(GeneratedHTTP, AccountHTTP, EarnHTTP, P2PHTTP, TradeHTTP):
    """Bitget async client."""

    def __init__(
        self,
        **args: Any,  # noqa: ANN401
    ) -> None:
        """Initialize the Bitget client."""
        super().__init__(**args)

    async def __aenter__(self) -> Self:
        """Async context manager entry."""
        await self.async_init()
        return self

    async def __aexit__(
        self,
        exc_type: type[BaseException] | None,
        exc_val: BaseException | None,
        exc_tb: Any | None,  # noqa: ANN401
    ) -> None:
        """Async context manager exit."""
        await self.close()

    async def close(self) -> None:
        """Release native HTTP resources held by the Rust extension."""
        self._native_client = None
