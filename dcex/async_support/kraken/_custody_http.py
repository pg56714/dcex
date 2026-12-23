"""Kraken Custody v0 endpoint mixins."""

from json import dumps
from typing import Any

from ._http_manager import HTTPManager


def _json_list(values: list[str] | None) -> str | None:
    """Pass a list filter to the native client, which sends one query key per value."""
    return None if values is None else dumps(values, separators=(",", ":"), allow_nan=False)


class TradeHTTPCustodyHTTP(HTTPManager):
    """
    Kraken Custody v0 vaults, tasks, deposits, withdrawals and transactions.

    Custody v0 signs with a Custody API user's key, passed as spot_api_key and
    spot_api_secret. Timestamps are RFC 3339 UTC with the Z offset, and IIBANs keep their
    spaces ("ABCD EFGH IJKL MNOP").
    """

    async def get_custody_vaults(
        self,
        *,
        org_iiban: str | None = None,
        quote_asset: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        vault_ids: list[str] | None = None,
        iibans: list[str] | None = None,
        members: list[str] | None = None,
        name: str | None = None,
        name_match: str | None = None,
        name_case: str | None = None,
        default_approvals_left: int | None = None,
        default_approvals_right: int | None = None,
        created_at_from: str | None = None,
        created_at_to: str | None = None,
        updated_at_from: str | None = None,
        updated_at_to: str | None = None,
        sort: str | None = None,
        resolve_policies: bool | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults.

        Vaults the caller can access, each valued in quote_asset. vault_ids, iibans and members
        send one query key per value; name_match is equals, starts_with or contains and
        name_case is sensitive or insensitive. resolve_policies=True adds each vault's
        otc_enabled flag.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-vaults
        """
        return await self._native_private(
            "get_custody_vaults",
            self._native_params(
                org_iiban=org_iiban,
                quote_asset=quote_asset,
                limit=limit,
                offset=offset,
                id=_json_list(vault_ids),
                iiban=_json_list(iibans),
                member=_json_list(members),
                name=name,
                name_match=name_match,
                name_case=name_case,
                default_approvals_left=default_approvals_left,
                default_approvals_right=default_approvals_right,
                created_at_from=created_at_from,
                created_at_to=created_at_to,
                updated_at_from=updated_at_from,
                updated_at_to=updated_at_to,
                sort=sort,
                resolve_policies="true" if resolve_policies else None,
            ),
        )

    async def get_custody_organizations(self) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/organizations.

        Organizations the caller belongs to.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-organizations
        """
        return await self._native_private("get_custody_organizations", self._native_params())

    async def get_custody_organization_balances(
        self, *, org_iiban: str, quote_asset: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/organizations/{org_iiban}/balances.

        Aggregate balance of an organization across its vaults, valued in quote_asset.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-balances
        """
        return await self._native_private(
            "get_custody_organization_balances",
            self._native_params(org_iiban=org_iiban, quote_asset=quote_asset),
        )

    async def get_custody_tasks(
        self,
        *,
        org_iiban: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        states: list[str] | None = None,
        current_user_decision: str | None = None,
        task_ids: list[str] | None = None,
        vault_ids: list[str] | None = None,
        actions: list[str] | None = None,
        created_at_from: str | None = None,
        created_at_to: str | None = None,
        updated_at_from: str | None = None,
        updated_at_to: str | None = None,
        expires_at_from: str | None = None,
        expires_at_to: str | None = None,
        sort: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/tasks.

        Custody tasks (approval requests) visible to the caller. List filters send one query
        key per value; task_ids are approval UUIDs.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-tasks
        """
        return await self._native_private(
            "get_custody_tasks",
            self._native_params(
                org_iiban=org_iiban,
                limit=limit,
                offset=offset,
                state=_json_list(states),
                current_user_decision=current_user_decision,
                id=_json_list(task_ids),
                vault_id=_json_list(vault_ids),
                action=_json_list(actions),
                created_at_from=created_at_from,
                created_at_to=created_at_to,
                updated_at_from=updated_at_from,
                updated_at_to=updated_at_to,
                expires_at_from=expires_at_from,
                expires_at_to=expires_at_to,
                sort=sort,
            ),
        )

    async def create_custody_task(
        self,
        *,
        instructions: list[dict[str, Any]],
        org_iiban: str | None = None,
        duration_seconds: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /v0/insto/custody/tasks.

        Raise a pending approval task from one or more instructions, each selected by its type
        (for example request_withdrawal or request_transfer_to_spot) with amounts as decimal
        strings. The instructions execute once the vault's quorum approves the task.
        Source: https://docs.kraken.com/api-reference/custody-external-api/create-task
        """
        return await self._native_private(
            "create_custody_task",
            self._native_params(
                instructions=dumps(instructions, separators=(",", ":"), allow_nan=False),
                org_iiban=org_iiban,
                duration_seconds=duration_seconds,
            ),
        )

    async def get_custody_task_activities(
        self,
        *,
        org_iiban: str | None = None,
        limit: int | None = None,
        offset: int | None = None,
        task_id: str | None = None,
        scope: str | None = None,
        vault_ids: list[str] | None = None,
        task_actions: list[str] | None = None,
        activity_actions: list[str] | None = None,
        created_at_from: str | None = None,
        created_at_to: str | None = None,
        user: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/tasks/activities.

        Task activities visible to the caller; list filters send one query key per value.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-task-activities
        """
        return await self._native_private(
            "get_custody_task_activities",
            self._native_params(
                org_iiban=org_iiban,
                limit=limit,
                offset=offset,
                task_id=task_id,
                scope=scope,
                vault_id=_json_list(vault_ids),
                task_action=_json_list(task_actions),
                activity_action=_json_list(activity_actions),
                created_at_from=created_at_from,
                created_at_to=created_at_to,
                user=user,
            ),
        )

    async def get_custody_task(self, *, task_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/tasks/{task_id}.

        One task with its instructions, reviewers and activity timeline.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-task-by-id
        """
        return await self._native_private("get_custody_task", self._native_params(task_id=task_id))

    async def get_custody_task_activity(self, *, activity_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/tasks/activities/{activity_id}.

        One task activity and the task it belongs to.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-task-activity-by-id
        """
        return await self._native_private(
            "get_custody_task_activity", self._native_params(activity_id=activity_id)
        )

    async def review_custody_task(
        self, *, task_id: str, decision: str, comment: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        POST /v0/insto/custody/tasks/{task_id}/review.

        Record the caller's decision ("approve" or "deny") on a task; an approval can complete
        the quorum and execute the task.
        Source: https://docs.kraken.com/api-reference/custody-external-api/review-task
        """
        return await self._native_private(
            "review_custody_task",
            self._native_params(task_id=task_id, type=decision, comment=comment),
        )

    async def get_custody_vault(self, *, vault_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}.

        Metadata for one vault.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-vault
        """
        return await self._native_private(
            "get_custody_vault", self._native_params(vault_id=vault_id)
        )

    async def get_custody_vault_balance(
        self, *, vault_id: str, quote_asset: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/balances.

        Aggregate vault valuation in quote_asset.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-vault-balance
        """
        return await self._native_private(
            "get_custody_vault_balance",
            self._native_params(vault_id=vault_id, quote_asset=quote_asset),
        )

    async def get_custody_vault_policies(self, *, vault_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/policies.

        Approval policies configured on the vault.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-vault-policies
        """
        return await self._native_private(
            "get_custody_vault_policies", self._native_params(vault_id=vault_id)
        )

    async def get_custody_vault_assets(self, *, vault_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/assets.

        Assets the vault supports.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-vault-assets
        """
        return await self._native_private(
            "get_custody_vault_assets", self._native_params(vault_id=vault_id)
        )

    async def get_custody_vault_asset_balances(
        self, *, vault_id: str, quote_asset: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/assets/balances.

        Per-asset spot, hold, available, staked and pledged quantities.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-vault-asset-balances
        """
        return await self._native_private(
            "get_custody_vault_asset_balances",
            self._native_params(vault_id=vault_id, quote_asset=quote_asset),
        )

    async def get_custody_deposit_methods(
        self, *, vault_id: str, asset: str | None = None, asset_class: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/deposit-methods.

        Deposit methods enabled for the vault; an asset filter needs its asset_class.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-deposit-methods
        """
        return await self._native_private(
            "get_custody_deposit_methods",
            self._native_params(vault_id=vault_id, asset=asset, asset_class=asset_class),
        )

    async def get_custody_deposit_addresses(self, *, vault_id: str, method_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/deposit-methods/{method_id}/addresses.

        Existing deposit addresses for a deposit method.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-deposit-addresses
        """
        return await self._native_private(
            "get_custody_deposit_addresses",
            self._native_params(vault_id=vault_id, method_id=method_id),
        )

    async def create_custody_deposit_address(self, *, vault_id: str, method_id: str) -> Any:  # noqa: ANN401
        """
        POST /v0/insto/custody/vaults/{vault_id}/deposit-methods/{method_id}/addresses.

        Generate a new deposit address for a deposit method.
        Source: https://docs.kraken.com/api-reference/custody-external-api/create-address
        """
        return await self._native_private(
            "create_custody_deposit_address",
            self._native_params(vault_id=vault_id, method_id=method_id),
        )

    async def get_custody_deposit_info(self, *, vault_id: str, asset: str, asset_class: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/deposits/info.

        Deposit methods, fees and minimums for one asset.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-deposit-info
        """
        return await self._native_private(
            "get_custody_deposit_info",
            self._native_params(vault_id=vault_id, asset=asset, asset_class=asset_class),
        )

    async def get_custody_transactions(
        self,
        *,
        vault_id: str,
        page_size: int | None = None,
        types: list[str] | None = None,
        sort: str | None = None,
        cursor: str | None = None,
        task_id: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/transactions.

        Custody movements of the vault; pass the response's next_cursor as cursor for the next
        page. The documented assets filter has no documented query encoding and is not sent.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-transactions
        """
        return await self._native_private(
            "get_custody_transactions",
            self._native_params(
                vault_id=vault_id,
                page_size=page_size,
                types=_json_list(types),
                sort=sort,
                cursor=cursor,
                task_id=task_id,
            ),
        )

    async def get_custody_transaction(self, *, vault_id: str, transaction_id: str) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/transactions/{transaction_id}.

        One custody movement.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-transaction
        """
        return await self._native_private(
            "get_custody_transaction",
            self._native_params(vault_id=vault_id, transaction_id=transaction_id),
        )

    async def get_custody_whitelist_addresses(
        self, *, vault_id: str, asset: str | None = None, asset_class: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/whitelist/addresses.

        Whitelisted withdrawal addresses; an asset filter needs its asset_class.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-whitelist-addresses
        """
        return await self._native_private(
            "get_custody_whitelist_addresses",
            self._native_params(vault_id=vault_id, asset=asset, asset_class=asset_class),
        )

    async def get_custody_withdrawal_methods(
        self, *, vault_id: str, asset: str | None = None, asset_class: str | None = None
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/withdrawal-methods.

        Withdrawal methods enabled for the vault; an asset filter needs its asset_class.
        Source: https://docs.kraken.com/api-reference/custody-external-api/list-withdrawal-methods
        """
        return await self._native_private(
            "get_custody_withdrawal_methods",
            self._native_params(vault_id=vault_id, asset=asset, asset_class=asset_class),
        )

    async def get_custody_withdrawal_info(
        self, *, vault_id: str, asset: str, asset_class: str
    ) -> Any:  # noqa: ANN401
        """
        GET /v0/insto/custody/vaults/{vault_id}/withdrawals/info.

        Withdrawal methods, fees and limits for one asset.
        Source: https://docs.kraken.com/api-reference/custody-external-api/get-withdrawal-info
        """
        return await self._native_private(
            "get_custody_withdrawal_info",
            self._native_params(vault_id=vault_id, asset=asset, asset_class=asset_class),
        )

    async def create_custody_withdrawal_fee_quote(
        self,
        *,
        vault_id: str,
        asset: str,
        asset_class: str,
        amount: str,
        fee_included: bool | None = None,
        address_name: str | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /v0/insto/custody/vaults/{vault_id}/withdrawals/fee-quotes.

        Quote withdrawal fee tiers before raising a request_withdrawal task; crypto quotes
        return the fee_quote_id that instruction needs. A quote moves no funds.
        Source: https://docs.kraken.com/api-reference/custody-external-api/create-withdrawal-fee-quote
        """
        return await self._native_private(
            "create_custody_withdrawal_fee_quote",
            self._native_params(
                vault_id=vault_id,
                asset=asset,
                asset_class=asset_class,
                amount=amount,
                fee_included=fee_included,
                address_name=address_name,
            ),
        )
