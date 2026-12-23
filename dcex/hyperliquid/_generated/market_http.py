"""Generated hyperliquid market HTTP methods."""

from typing import Any

from .._trade_http import TradeHTTP


class GeneratedMarketHTTP(TradeHTTP):
    """Market API methods."""

    def get_outcome_templates(self) -> Any:  # noqa: ANN401
        """
        Query outcomeTemplates.

        Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/hip-4-deployer-actions#action-format
        """
        return self._native_public("get_outcome_templates", self._native_params())

    def get_gossip_priority_auction_status(self) -> Any:  # noqa: ANN401
        """
        Query gossipPriorityAuctionStatus.

        Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/priority-fees#gossip-read-priority
        """
        return self._native_public("get_gossip_priority_auction_status", self._native_params())
