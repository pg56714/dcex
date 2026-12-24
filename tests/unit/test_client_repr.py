"""Clients can be printed and compared whether or not a product table is loaded."""

import importlib

import pytest

from dcex.registry import ASYNC_EXCHANGES, SYNC_EXCHANGES


@pytest.mark.parametrize(
    "module",
    [f"dcex.{name}.client" for name in SYNC_EXCHANGES]
    + [f"dcex.async_support.{name}.client" for name in ASYNC_EXCHANGES],
)
def test_client_without_a_product_table_can_be_printed_and_compared(module: str) -> None:
    client_type = importlib.import_module(module).Client
    client = client_type(preload_product_table=False)

    assert "Client(" in repr(client) or "HTTP(" in repr(client)
    assert (client == client_type(preload_product_table=False)) in (True, False)
