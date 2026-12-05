"""Binance async client module."""
# pylint: disable=unused-argument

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
    """Binance async client for trading operations."""

    def __init__(
        self,
        **args: Any,  # noqa: ANN401
    ) -> None:
        """
        Initialize the Binance client.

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
