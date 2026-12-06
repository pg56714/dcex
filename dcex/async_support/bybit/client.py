"""Bybit async client module."""
# pylint: disable=unused-argument

from typing import Any

from ._account_http import AccountHTTP
from ._asset_http import AssetHTTP
from ._earn_http import EarnHTTP
from ._generated import GeneratedHTTP
from ._market_http import MarketHTTP
from ._p2p_http import P2PHTTP
from ._position_http import PositionHTTP
from ._rfq_http import RFQHTTP
from ._spot_x_http import SpotXHTTP
from ._trade_http import TradeHTTP


class Client(
    GeneratedHTTP,
    TradeHTTP,
    AccountHTTP,
    EarnHTTP,
    SpotXHTTP,
    RFQHTTP,
    P2PHTTP,
    AssetHTTP,
    PositionHTTP,
    MarketHTTP,
):
    """Bybit async client for trading operations."""

    def __init__(
        self,
        **args: Any,  # noqa: ANN401
    ) -> None:
        """
        Initialize the Bybit client.

        Args:
            **args: Additional arguments passed to parent classes.
        """
        super().__init__(**args)

    async def __aenter__(self) -> "Client":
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
