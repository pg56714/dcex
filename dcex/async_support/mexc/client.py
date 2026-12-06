"""MEXC async client module."""

from dataclasses import dataclass

from ._account_http import AccountHTTP
from ._broker_http import BrokerHTTP
from ._market_http import MarketHTTP
from ._p2p_http import P2PHTTP
from ._trade_http import TradeHTTP


@dataclass
class Client(MarketHTTP, AccountHTTP, TradeHTTP, BrokerHTTP, P2PHTTP):
    """MEXC async client."""
