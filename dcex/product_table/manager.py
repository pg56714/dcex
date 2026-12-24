"""Product table management module."""

import threading

from .. import _native
from ..registry import SYNC_EXCHANGES
from . import fetch
from ._query import (
    ProductTableError,
    ProductTableQueryMixin,
    check_exchange_name,
    instance_key,
)

# Re-exported so ``from dcex.product_table.manager import ProductTableError`` keeps working.
__all__ = ["ProductTableError", "ProductTableManager", "VALID_EXCHANGES"]

# Derived from the canonical registry so the sync fetch list cannot drift from
# the async one or from the registry. Order follows SYNC_EXCHANGES.
VALID_EXCHANGES = [getattr(fetch, name) for name in SYNC_EXCHANGES]


class ProductTableManager(ProductTableQueryMixin):
    """
    Exchange Product Mapping Table.

    This table provides a structured mapping between product symbols and their
    corresponding exchange-specific symbols, along with key trading attributes.
    It helps standardize the representation of products across different exchanges.

    Fetching, normalization, indexing, and querying are implemented by the Rust
    core. This class preserves the synchronous Python query API without a
    heavy table runtime dependency.
    """

    _instance = {}
    _loading: dict[object, threading.Lock] = {}

    @classmethod
    def get_instance(
        cls, exchange_name: str | None = None, perp_dexs: list[str] | None = None
    ) -> "ProductTableManager":
        """
        Get or create a ProductTableManager instance for the specified exchange.

        Args:
            exchange_name: Name of the exchange to initialize for
            perp_dexs: Hyperliquid only. Builder-deployed (HIP-3) perp DEXs to load; the
                first perp DEX and spot always load. None loads every DEX.

        Returns:
            ProductTableManager: The singleton instance
        """
        check_exchange_name(exchange_name)

        key = instance_key(exchange_name, perp_dexs)
        if key not in cls._instance:
            # Calls that arrive meanwhile wait for this download instead of starting their own.
            with cls._loading.setdefault(key, threading.Lock()):
                if key not in cls._instance:
                    instance = cls()
                    instance._initialize(exchange_name=exchange_name, perp_dexs=perp_dexs)
                    cls._instance[key] = instance
        return cls._instance[key]

    def _initialize(
        self, exchange_name: str | None = None, perp_dexs: list[str] | None = None
    ) -> None:
        """Initialize the product table by fetching data from valid exchanges."""
        table = self._fetch_product_tables(exchange_name, perp_dexs)
        self._apply(table, exchange_name, perp_dexs)

    def _fetch_product_tables(
        self, exchange_name: str | None = None, perp_dexs: list[str] | None = None
    ) -> _native.ProductTable:
        """
        Fetch product tables through the Rust core.
        """
        try:
            if perp_dexs is None:
                table = _native.fetch_product_table(exchange_name)
            else:
                table = _native.fetch_product_table(exchange_name, perp_dexs=perp_dexs)
        except (RuntimeError, ValueError) as exc:
            raise ProductTableError(str(exc)) from exc
        if table.height == 0:
            raise ProductTableError("Failed to fetch product tables from any exchange")
        return table

    def refresh(self, exchange_name: str | None = None, perp_dexs: list[str] | None = None) -> None:
        """
        Load the product table again. Clients that use this table see the new rows at once.

        Args:
            exchange_name: One exchange of a table that holds every exchange; the others
                keep their rows. None loads again what the table holds.
            perp_dexs: Hyperliquid only. The builder perp DEXs to load from now on; None
                keeps the current choice.
        """
        exchange_name, perp_dexs = self._refresh_scope(exchange_name, perp_dexs)
        self._initialize(exchange_name=exchange_name, perp_dexs=perp_dexs)
