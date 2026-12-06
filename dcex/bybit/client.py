"""
Bybit Client.

This module provides the main client class that combines all Bybit API
functionality including trading, account management, asset operations,
position management, and market data.
"""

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
    """
    Main Bybit client combining all API functionality.

    This client inherits from all HTTP manager classes to provide
    a unified interface for all Bybit API operations including:
    - Trading operations (orders, executions)
    - Account management (balances, settings)
    - Asset operations (deposits, withdrawals, transfers)
    - Position management (leverage, PnL)
    - Market data (instruments, klines, orderbook)

    Args:
        **args: Arguments passed to the base HTTPManager class
    """

    def __init__(
        self,
        **args: Any,  # noqa: ANN401
    ) -> None:
        """
        Initialize the Bybit client.

        Args:
            **args: Arguments passed to the base HTTPManager class
        """
        super().__init__(**args)
