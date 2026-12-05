"""Binance API client for spot and futures trading."""

from typing import Any

from ._api_referral_http import ApiReferralHTTP
from ._block_match_http import BlockMatchHTTP
from ._caas_http import CaasHTTP
from ._coin_futures_http import CoinFuturesHTTP
from ._convert_http import ConvertHTTP
from ._discount_buy_http import DiscountBuyHTTP
from ._equity_option_http import EquityOptionHTTP
from ._fpsl_http import FpslHTTP
from ._generated import GeneratedHTTP
from ._hk_equity_http import HkEquityHTTP
from ._institutional_loan_http import InstitutionalLoanHTTP
from ._link_plus_http import LinkPlusHTTP
from ._portfolio_account_http import PortfolioAccountHTTP
from ._vip_caas_http import VipCaasHTTP
from ._vip_service_http import VipServiceHTTP


class Client(
    CoinFuturesHTTP,
    ConvertHTTP,
    InstitutionalLoanHTTP,
    BlockMatchHTTP,
    DiscountBuyHTTP,
    PortfolioAccountHTTP,
    FpslHTTP,
    VipServiceHTTP,
    ApiReferralHTTP,
    CaasHTTP,
    HkEquityHTTP,
    EquityOptionHTTP,
    VipCaasHTTP,
    LinkPlusHTTP,
    GeneratedHTTP,
):
    """
    Unified Binance API client combining trading, account, and market data functionality.

    This client provides access to all Binance API endpoints for both spot and futures trading,
    including order management, account information, and market data retrieval.
    """

    def __init__(
        self,
        **args: Any,  # noqa: ANN401
    ) -> None:
        """
        Initialize the Binance API client.

        Args:
            **args: Keyword arguments passed to the HTTP manager, including:
                api_key: Binance API key for authenticated requests.
                api_secret: Binance API secret for request signing.
                timeout: Request timeout in seconds (default: 10).
                logger: Custom logger instance.
                preload_product_table: Whether to preload product table (default: True).
        """
        super().__init__(**args)
