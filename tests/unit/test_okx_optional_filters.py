"""OKX filters the docs mark optional can be omitted: sprdId, subAcct and supCollateral."""
# ruff: noqa: ANN001, ANN202, D103

import pytest

RESPONSE = (200, {}, {"code": "0", "data": []})
EXPECTED = [
    ("get_spread_public_trades", []),
    ("get_subaccount_bills", []),
    ("get_flexible_loan_max_loan", [("borrowCcy", "USDT")]),
]


class _SyncNative:
    def __init__(self) -> None:
        self.calls: list[tuple[str, list[tuple[str, str]]]] = []

    def public_request_json(self, method_name, params):
        self.calls.append((method_name, params))
        return RESPONSE

    def private_request_json(self, method_name, params):
        self.calls.append((method_name, params))
        return RESPONSE


class _AsyncNative:
    def __init__(self) -> None:
        self.calls: list[tuple[str, list[tuple[str, str]]]] = []

    async def public_request_json_async(self, method_name, params):
        self.calls.append((method_name, params))
        return RESPONSE

    async def private_request_json_async(self, method_name, params):
        self.calls.append((method_name, params))
        return RESPONSE


def test_sync_okx_optional_filters_can_be_omitted() -> None:
    from dcex.okx.client import Client

    client = object.__new__(Client)
    native = _SyncNative()
    client._native_client = native

    client.get_spread_public_trades()
    client.get_subaccount_bills()
    client.get_flexible_loan_max_loan("USDT")

    assert native.calls == EXPECTED


@pytest.mark.asyncio
async def test_async_okx_optional_filters_can_be_omitted() -> None:
    from dcex.async_support.okx.client import Client

    client = object.__new__(Client)
    native = _AsyncNative()
    client._native_client = native

    await client.get_spread_public_trades()
    await client.get_subaccount_bills()
    await client.get_flexible_loan_max_loan("USDT")

    assert native.calls == EXPECTED
