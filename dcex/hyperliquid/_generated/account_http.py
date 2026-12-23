"""Generated hyperliquid account HTTP methods."""

from typing import Any

from .._trade_http import TradeHTTP


class GeneratedAccountHTTP(TradeHTTP):
    """Account API methods."""

    def get_user_to_multi_sig_signers(self, *, user: str) -> Any:  # noqa: ANN401
        """
        Query userToMultiSigSigners.

        Source: https://github.com/hyperliquid-dex/hyperliquid-python-sdk/blob/2fdb18f9517675ea03695a0962bd19eece9c83f0/hyperliquid/info.py#L626
        """
        return self._native_public("get_user_to_multi_sig_signers", self._native_params(user=user))

    def get_extra_agents(self, *, user: str) -> Any:  # noqa: ANN401
        """
        Query extraAgents.

        Source: https://github.com/hyperliquid-dex/hyperliquid-python-sdk/blob/2fdb18f9517675ea03695a0962bd19eece9c83f0/hyperliquid/info.py#L763
        """
        return self._native_public("get_extra_agents", self._native_params(user=user))

    def get_user_auth_state(self, *, user: str) -> Any:  # noqa: ANN401
        """
        Query userAuthState.

        Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/info-endpoint#query-a-users-authentication-state
        """
        return self._native_public("get_user_auth_state", self._native_params(user=user))

    def get_user_star_state(self, *, user: str) -> Any:  # noqa: ANN401
        """
        Query userStarState.

        Source: https://hyperliquid.gitbook.io/hyperliquid-docs/for-developers/api/hip-3-deployer-actions#user-star-state
        """
        return self._native_public("get_user_star_state", self._native_params(user=user))
