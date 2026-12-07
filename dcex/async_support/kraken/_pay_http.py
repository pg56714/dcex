"""Kraken Pay endpoint mixins."""

from typing import Any

from ._http_manager import HTTPManager


class TradeHTTPPayHTTP(HTTPManager):
    """Kraken Pay payment requests, transfers and paylinks."""

    async def create_pay_request(
        self,
        *,
        amount: str,
        asset: str,
        external_id: str,
        expire_after_seconds: int | None = None,
        from_: str | None = None,
        note: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/request/create.

        Request amount of asset from the Kraktag in from_, or get a view link to share when
        from_ is omitted; the request expires after 90 days unless expire_after_seconds is set.
        external_id is your unique ID for the request: 1 to 16 bytes as unpadded base64.
        Source: https://docs.kraken.com/api-reference/request/create-a-payment-request
        """
        return await self._native_private(
            "create_pay_request",
            self._native_params(
                amount=amount,
                asset=asset,
                expire_after_seconds=expire_after_seconds,
                from_=from_,
                note=note,
                external_id=external_id,
            ),
        )

    async def cancel_pay_request(self, *, external_id: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/request/cancel.

        Cancel the payment request with this external_id.
        Source: https://docs.kraken.com/api-reference/request/cancel-a-payment-request
        """
        return await self._native_private(
            "cancel_pay_request", self._native_params(external_id=external_id)
        )

    async def create_pay_transfer(
        self,
        *,
        amount: str,
        asset: str,
        to: str,
        external_id: str,
        note: str | None = None,
        return_for: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/transfer/create.

        Send amount of asset to the Kraktag in to. API transfers have no second confirmation;
        they execute on submit, and the final status arrives at your callback. external_id is
        your unique ID (1 to 16 bytes as unpadded base64); return_for names the external_id of
        a transfer this one returns.
        Source: https://docs.kraken.com/api-reference/transfer/create-a-pay-transfer
        """
        return await self._native_private(
            "create_pay_transfer",
            self._native_params(
                amount=amount,
                asset=asset,
                note=note,
                return_for=return_for,
                to=to,
                external_id=external_id,
            ),
        )

    async def cancel_pay_transfer(self, *, external_id: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/transfer/cancel.

        Cancel a Pay transfer, or a paylink nobody has claimed yet.
        Source: https://docs.kraken.com/api-reference/transfer/cancel-a-pay-transfer-or-an-unclaimed-paylink
        """
        return await self._native_private(
            "cancel_pay_transfer", self._native_params(external_id=external_id)
        )

    async def create_paylink_code(
        self, *, amount: str, asset: str, external_id: str, note: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/paylink/create.

        Create a paylink for amount of asset. It needs the withdraw permission and executes on
        submit; the code is generated asynchronously, so fetch it with get_paylink_code, and
        cancel_pay_transfer cancels the paylink while it is unclaimed.
        Source: https://docs.kraken.com/api-reference/paylink/create-a-paylink-code
        """
        return await self._native_private(
            "create_paylink_code",
            self._native_params(amount=amount, asset=asset, note=note, external_id=external_id),
        )

    async def get_paylink_code(self, *, external_id: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/paylink/get.

        The code of the paylink created with this external_id; Kraken returns an error until
        it is generated.
        Source: https://docs.kraken.com/api-reference/paylink/get-the-generated-paylink-code
        """
        return await self._native_private(
            "get_paylink_code", self._native_params(external_id=external_id)
        )

    async def get_paylink_config(self) -> Any:  # noqa: ANN401
        """
        POST /0/private/Pay/paylink/config.

        The account's paylink configuration.
        Source: https://docs.kraken.com/api-reference/paylink/get-paylink-configuration
        """
        return await self._native_private("get_paylink_config", self._native_params())
