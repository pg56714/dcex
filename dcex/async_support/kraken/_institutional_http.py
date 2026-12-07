"""Kraken Institutional OTC and Prime endpoint mixins."""

from json import dumps
from typing import Any

from ._http_manager import HTTPManager


class TradeHTTPInstitutionalHTTP(HTTPManager):
    """OTC desk and Prime settlement methods (Kraken Institutional)."""

    async def create_otc_quote_request(
        self,
        *,
        base: str,
        quote: str,
        side: str,
        amount: str | None = None,
        total: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/CreateOtcQuoteRequest.

        Ask the OTC desk for a quote to buy or sell (side) base priced in quote. Pass exactly one
        of amount (base quantity) or total (quote quantity to spend or receive); accept or
        reject the returned quote with update_otc_quote.
        Source: https://docs.kraken.com/api-reference/quotes/create-otc-quote
        """
        return await self._native_private(
            "create_otc_quote_request",
            self._native_params(base=base, quote=quote, type=side, amount=amount, total=total),
        )

    async def update_otc_quote(self, *, quote_id: str, status: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/UpdateOtcQuote.

        Accept or reject an OTC quote (status "accepted" or "rejected"); accepting trades at
        the quoted price.
        Source: https://docs.kraken.com/api-reference/quotes/update-otc-quote
        """
        return await self._native_private(
            "update_otc_quote", self._native_params(quote_id=quote_id, status=status)
        )

    async def get_otc_pairs(self) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcPairs.

        Pairs the OTC desk quotes.
        Source: https://docs.kraken.com/api-reference/quotes/get-otc-pairs
        """
        return await self._native_private("get_otc_pairs", self._native_params())

    async def get_otc_active_quotes(self, *, vault_id: str | None = None) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcActiveQuotes.

        Quotes that are still open; vault_id limits custody OTC quotes to one vault.
        Source: https://docs.kraken.com/api-reference/quotes/get-otc-active-quotes
        """
        return await self._native_private(
            "get_otc_active_quotes", self._native_params(vault_id=vault_id)
        )

    async def get_otc_historical_quotes(self) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcHistoricalQuotes.

        Past OTC quotes.
        Source: https://docs.kraken.com/api-reference/quotes/get-otc-historical-quotes
        """
        return await self._native_private("get_otc_historical_quotes", self._native_params())

    async def get_otc_exposures(self) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcExposures.

        Maximum and used OTC exposure.
        Source: https://docs.kraken.com/api-reference/quotes/get-otc-exposures
        """
        return await self._native_private("get_otc_exposures", self._native_params())

    async def get_otc_spot_trade_history(
        self,
        *,
        start_date: int,
        end_date: int,
        offset: int | None = None,
        limit: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcSpotTradeHistory.

        Booked OTC spot trades between start_date and end_date (inclusive Unix seconds,
        end_date after start_date), newest first; the server caps limit at 1000 (default 100).
        Source: https://docs.kraken.com/api-reference/trades/get-otc-spot-trade-history
        """
        return await self._native_private(
            "get_otc_spot_trade_history",
            self._native_params(
                start_date=start_date, end_date=end_date, offset=offset, limit=limit
            ),
        )

    async def get_otc_options_trade_history(
        self,
        *,
        start_date: int,
        end_date: int,
        offset: int | None = None,
        limit: int | None = None,
        open_only: bool | None = None,
        updated_after: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetOtcOptionsTradeHistory.

        Booked OTC options trades between start_date and end_date (inclusive Unix seconds,
        end_date after start_date), newest first. open_only keeps unexpired opening trades
        that are not closed; updated_after (Unix seconds) keeps trades updated since then.
        Source: https://docs.kraken.com/api-reference/trades/get-otc-options-trade-history
        """
        return await self._native_private(
            "get_otc_options_trade_history",
            self._native_params(
                start_date=start_date,
                end_date=end_date,
                offset=offset,
                limit=limit,
                open_only=open_only,
                updated_after=updated_after,
            ),
        )

    async def check_otc_client(self) -> Any:  # noqa: ANN401
        """
        POST /0/private/CheckOtcClient.

        The account's OTC Portal permissions.
        Source: https://docs.kraken.com/api-reference/quotes/check-otc-eligibility
        """
        return await self._native_private("check_otc_client", self._native_params())

    async def get_prime_settlement_batch(self, *, batch_id: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/GetPrimeSettlementBatch.

        One Prime settlement batch with its legs, their settlement status and the trade IDs.
        Source: https://docs.kraken.com/api-reference/settlement/get-prime-settlement-batch
        """
        return await self._native_private(
            "get_prime_settlement_batch", self._native_params(batch_id=batch_id)
        )

    async def get_prime_settlement_batches(
        self,
        *,
        statuses: list[str] | None = None,
        from_: int | None = None,
        until: int | None = None,
        limit: int | None = None,
        offset: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /0/private/ListPrimeSettlementBatches.

        Prime settlement batches, newest first. statuses filters by unsettled,
        partially_settled, settled or completed; from_ (exclusive) and until (inclusive) are
        Unix milliseconds; the server caps limit at 200 (default 50).
        Source: https://docs.kraken.com/api-reference/settlement/list-prime-settlement-batches
        """
        return await self._native_private(
            "get_prime_settlement_batches",
            self._native_params(
                statuses=dumps(statuses, separators=(",", ":"), allow_nan=False)
                if statuses is not None
                else None,
                from_=from_,
                until=until,
                limit=limit,
                offset=offset,
            ),
        )

    async def create_prime_settlement_batch(self, *, asset_kind: str | None = None) -> Any:  # noqa: ANN401
        """
        POST /0/private/CreatePrimeSettlementBatch.

        Batch the unsettled Prime trades of one asset_kind ("currency" by default, or
        "tokenized_equity"); one active batch per kind. Poll get_prime_settlement_batch until
        it is confirmed before settling a leg.
        Source: https://docs.kraken.com/api-reference/settlement/create-prime-settlement-batch
        """
        return await self._native_private(
            "create_prime_settlement_batch", self._native_params(asset_kind=asset_kind)
        )

    async def settle_prime_settlement_batch_asset(self, *, batch_id: str, asset: str) -> Any:  # noqa: ANN401
        """
        POST /0/private/SettlePrimeSettlementBatchAsset.

        Start the transfer that settles the outgoing leg for asset in a confirmed batch; it
        executes on submit, and calling again for a settled or settling leg does not transfer
        twice.
        Source: https://docs.kraken.com/api-reference/settlement/settle-prime-settlement-batch-asset
        """
        return await self._native_private(
            "settle_prime_settlement_batch_asset",
            self._native_params(batch_id=batch_id, asset=asset),
        )
