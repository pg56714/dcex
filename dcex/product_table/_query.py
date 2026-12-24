"""Python compatibility layer for the Rust product table."""

import threading
from pathlib import Path
from typing import Any, cast

from .. import _native
from ..registry import SYNC_EXCHANGES


class ProductTableError(Exception):
    """Exception raised for product table related errors."""


def instance_key(
    exchange_name: str | None, perp_dexs: list[str] | None
) -> str | tuple[str | None, tuple[str, ...]] | None:
    """Cache tables per exchange and, for Hyperliquid, per set of builder perp DEXs."""
    if perp_dexs is None:
        return exchange_name
    if isinstance(perp_dexs, str):
        raise ProductTableError("perp_dexs must be a list of DEX names, not a string")
    return (exchange_name, tuple(sorted(set(perp_dexs))))


def check_exchange_name(exchange_name: str | None) -> None:
    """Reject a name that is not an exchange; ``None`` stands for every exchange."""
    if exchange_name is not None and exchange_name not in SYNC_EXCHANGES:
        raise ProductTableError(
            f"Invalid exchange_name: {exchange_name}. Valid: {sorted(SYNC_EXCHANGES)}"
        )


# Held while a manager's table is changed, which takes milliseconds; never while fetching.
_UPDATE_LOCK = threading.Lock()


class ProductTableQueryMixin:
    """Expose the existing Python query API through the Rust product table."""

    # The rows as last loaded; a refresh assigns a new table and leaves this one as it is.
    product_table: _native.ProductTable
    # The handle clients hold; a refresh changes it in place, so they see the new rows.
    _native_table: _native.ProductTable
    # What is loaded: the exchange (None for all) and its Hyperliquid perp DEXs.
    _scope: tuple[str | None, list[str] | None] | None = None

    def _build_indexes(self) -> None:
        """Build the Rust indexes from the current table rows."""
        self.product_table = _coerce_product_table(self.product_table)
        if "_native_table" in self.__dict__:
            self._native_table._replace(self.product_table)
        else:
            self._native_table = self.product_table._share()

    def _refresh_scope(
        self, exchange_name: str | None, perp_dexs: list[str] | None
    ) -> tuple[str | None, list[str] | None]:
        """Return what a refresh fetches: what is loaded, or one exchange of a full table."""
        check_exchange_name(exchange_name)
        if self._scope is None:
            return exchange_name, perp_dexs
        loaded, loaded_dexs = self._scope
        if exchange_name is None:
            exchange_name = loaded
        elif loaded is not None and exchange_name != loaded:
            raise ProductTableError(
                f"This table holds {loaded} only; "
                f"load {exchange_name} with ProductTableManager.get_instance({exchange_name!r})"
            )
        return exchange_name, loaded_dexs if perp_dexs is None else perp_dexs

    def _apply(
        self, table: _native.ProductTable, exchange_name: str | None, perp_dexs: list[str] | None
    ) -> None:
        """Take fetched rows, keeping the loaded rows of exchanges they do not cover."""
        table = _coerce_product_table(table)
        with _UPDATE_LOCK:
            if self._scope is None:
                self._scope = (exchange_name, perp_dexs)
            else:
                loaded = self._scope[0]
                if loaded is None and exchange_name is not None:
                    table = self.product_table._with_exchange_from(exchange_name, table)
                else:
                    table = table._with_missing_exchanges_from(self.product_table)
                self._scope = (loaded, perp_dexs)
            self.product_table = table
            self._build_indexes()

    @property
    def df(self) -> _native.ProductTable:
        """Return the native product table kept for source compatibility."""
        return self.product_table

    def rows(self) -> list[dict[str, str]]:
        """Return product table rows."""
        return self.product_table.to_dicts()

    def to_dicts(self) -> list[dict[str, str]]:
        """Return product table rows."""
        return self.rows()

    def write_csv(self, path: str | Path) -> None:
        """Write product table rows to CSV."""
        self.product_table.write_csv(path)

    def _call(self, method: str, *args: object, **kwargs: object) -> Any:  # noqa: ANN401
        try:
            return getattr(self._native_table, method)(*args, **kwargs)
        except ValueError as exc:
            raise ProductTableError(str(exc)) from exc

    def get(
        self,
        key: str,
        product_symbol: str | None = None,
        exchange: str | None = None,
        product_type: str | None = None,
        exchange_type: str | None = None,
        exchange_symbol: str | None = None,
    ) -> str:
        """Return one product-table field matching all supplied filters."""
        return self._call(
            "get",
            key,
            product_symbol,
            exchange,
            product_type,
            exchange_type,
            exchange_symbol,
        )

    def get_exchange_symbol(self, exchange: str, product_symbol: str) -> str:
        """Return the exchange-specific symbol for a canonical product symbol."""
        return self._call("get_exchange_symbol", str(exchange), product_symbol)

    def get_product_symbol(
        self,
        exchange: str,
        exchange_symbol: str,
        product_type: str | None = None,
        exchange_type: str | None = None,
    ) -> str:
        """Return the canonical product symbol for an exchange-specific symbol."""
        return self._call(
            "get_product_symbol",
            str(exchange),
            exchange_symbol,
            product_type,
            exchange_type,
        )

    def get_product_type(
        self,
        exchange: str,
        product_symbol: str | None = None,
        exchange_symbol: str | None = None,
    ) -> str:
        """Return the canonical product type."""
        return self._call(
            "get_product_type",
            str(exchange),
            product_symbol,
            exchange_symbol,
        )

    def get_exchange_type(
        self,
        exchange: str,
        product_symbol: str | None = None,
        exchange_symbol: str | None = None,
    ) -> str:
        """Return the exchange-specific product type."""
        return self._call(
            "get_exchange_type",
            str(exchange),
            product_symbol,
            exchange_symbol,
        )

    def get_base_currency(self, exchange: str, product_symbol: str) -> str:
        """Return the base currency."""
        return self._call("get_base_currency", str(exchange), product_symbol)

    def get_quote_currency(self, exchange: str, product_symbol: str) -> str:
        """Return the quote currency."""
        return self._call("get_quote_currency", str(exchange), product_symbol)

    def get_trading_details(self, exchange: str, product_symbol: str) -> dict[str, str]:
        """Return precision, minimum size and contract details."""
        return self._call("get_trading_details", str(exchange), product_symbol)

    def get_exchange_symbols(
        self,
        exchange: str,
        product_type: str | None = None,
        exchange_type: str | None = None,
    ) -> list[str]:
        """Return exchange symbols matching the supplied filters."""
        return self._call(
            "get_exchange_symbols",
            str(exchange),
            product_type,
            exchange_type,
        )

    def get_product_symbols(
        self,
        exchange: str,
        product_type: str | None = None,
        exchange_type: str | None = None,
    ) -> list[str]:
        """Return canonical product symbols matching the supplied filters."""
        return self._call(
            "get_product_symbols",
            str(exchange),
            product_type,
            exchange_type,
        )


def _coerce_product_table(value: object) -> _native.ProductTable:
    if isinstance(value, _native.ProductTable):
        return value
    return _native.ProductTable(cast("list[dict[str, str]]", value))
