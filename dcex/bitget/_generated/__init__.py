"""Compose generated domain methods with the handwritten client bases."""

from .._market_http import MarketHTTP
from .affiliate_http import GeneratedAffiliateHTTP
from .announcements_http import GeneratedAnnouncementsHTTP
from .broker_http import GeneratedBrokerHTTP
from .cfd_http import GeneratedCfdHTTP
from .copy_trading_http import GeneratedCopyTradingHTTP
from .custody_http import GeneratedCustodyHTTP
from .earn_http import GeneratedEarnHTTP
from .institutional_loan_http import GeneratedInstitutionalLoanHTTP
from .loan_http import GeneratedLoanHTTP
from .margin_http import GeneratedMarginHTTP
from .market_http import GeneratedMarketHTTP
from .p2p_http import GeneratedP2pHTTP
from .stocks_http import GeneratedStocksHTTP
from .stp_http import GeneratedStpHTTP
from .tax_http import GeneratedTaxHTTP
from .transfers_http import GeneratedTransfersHTTP
from .withdrawals_http import GeneratedWithdrawalsHTTP


class GeneratedHTTP(
    GeneratedAffiliateHTTP,
    GeneratedAnnouncementsHTTP,
    GeneratedBrokerHTTP,
    GeneratedCfdHTTP,
    GeneratedCopyTradingHTTP,
    GeneratedCustodyHTTP,
    GeneratedEarnHTTP,
    GeneratedInstitutionalLoanHTTP,
    GeneratedLoanHTTP,
    GeneratedMarginHTTP,
    GeneratedMarketHTTP,
    GeneratedP2pHTTP,
    GeneratedStocksHTTP,
    GeneratedStpHTTP,
    GeneratedTaxHTTP,
    GeneratedTransfersHTTP,
    GeneratedWithdrawalsHTTP,
    MarketHTTP,
):
    """Business-specific generated methods with compatible base precedence."""
