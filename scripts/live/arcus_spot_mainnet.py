"""
Buy about 7 USDG of AAPL on Arcus Spot mainnet and sell it back. This trades real funds.

The key of the ARCUS_ADDRESS wallet is asked for without echo, kept in memory and never written.
Nothing is sent until you type YES. Sources: tests/arcus_spot.py.

    uv run --no-sync --with eth-account --with certifi python -m scripts.live.arcus_spot_mainnet
"""

import asyncio
import os
from getpass import getpass
from typing import Any

import pytest
from dotenv import load_dotenv

from tests.arcus_spot import (
    FLOAT_SAFE_STEP,
    MAINNET,
    SLIPPAGE_BPS,
    Chain,
    spot_client,
    stop,
    token_addresses,
    token_balance,
    trade,
    value_of,
)

SPEND = 7_000_000  # 7 USDG at 6 decimals; Arcus requires about 5
MAX_COST = 300_000  # Refuse a round trip quoted to lose more than 0.30 USDG.


def usdg(amount: int) -> str:
    """Format atomic USDG."""
    return f"{amount / 1_000_000:.6f} USDG"


async def quoted(client: Any, sell: str, buy: str, amount: int, owner: str) -> int:  # noqa: ANN401
    """Return what a firm quote would deliver now, without signing it."""
    quotes = await value_of(
        client.get_quote(sell, buy, str(amount), owner, slippage_bps=SLIPPAGE_BPS)
    )
    return next(int(row["buyAmount"]) for row in quotes["all"] if row["venue"] == "arcus")


async def round_trip(client: Any, chain: Chain, account: Any) -> None:  # noqa: ANN401
    """Check funds and cost, ask once, then buy and sell back."""
    cash, stock = await token_addresses(client, MAINNET)
    start, held = await token_balance(client, cash), await token_balance(client, stock)
    print(f"Wallet {account.address}: {usdg(start)}, {held / 10**18:.9f} {MAINNET.stock}")
    if start < SPEND:
        stop(f"the wallet needs {usdg(SPEND)} on Robinhood Chain; nothing was sent")
    shares = await quoted(client, cash, stock, SPEND, account.address)
    back = await quoted(client, stock, cash, shares, account.address)
    print(f"Quote: {usdg(SPEND)} -> {shares / 10**18:.9f} {MAINNET.stock} -> {usdg(back)}")
    if SPEND - back > MAX_COST:
        stop(f"the round trip would cost {usdg(SPEND - back)}; nothing was sent")
    if input("Type YES to place both real trades: ").strip() != "YES":
        stop("cancelled; nothing was sent")

    received, failure = await trade(client, chain, account, cash, stock, SPEND)
    if failure:
        stop(f"the buy failed and moved no funds: {failure}")
    print(f"Bought {received / 10**18:.18f} {MAINNET.stock}")
    # The exact amount first: this shows whether mainnet makers keep every digit.
    returned, failure = await trade(client, chain, account, stock, cash, received)
    if failure:
        print(f"Selling the exact amount failed and moved no funds: {failure}")
        rounded = received - received % FLOAT_SAFE_STEP
        returned, failure = await trade(client, chain, account, stock, cash, rounded)
        if failure:
            stop(f"selling the rounded amount failed too, {MAINNET.stock} is still held: {failure}")
        print("Selling the rounded amount settled")
    else:
        print("Selling the exact amount settled")
    print(f"PASSED: sold for {usdg(returned)}, total cost {usdg(SPEND - returned)}")


async def run() -> None:
    """Sign in with the wallet key and run the round trip."""
    from eth_account import Account  # pyright: ignore[reportMissingImports]

    load_dotenv()
    address = os.environ["ARCUS_ADDRESS"]
    print(f"Private key of {address} (input stays hidden):")
    try:
        account = Account.from_key(getpass("").strip())
    except Exception:  # noqa: BLE001 - the original error could repeat the key
        account = None
    if account is None:
        stop("that is not a private key; nothing was sent")
    if account.address.lower() != address.lower():
        stop(f"that key belongs to {account.address}, not ARCUS_ADDRESS; nothing was sent")
    chain = Chain(MAINNET)
    chain.check_network()
    client = spot_client("sync", account.address, MAINNET)
    try:
        await round_trip(client, chain, account)
    finally:
        client.close()


def main() -> int:
    """Run the round trip and report the outcome in one line."""
    try:
        asyncio.run(run())
    except pytest.fail.Exception as reason:
        print(f"STOPPED: {reason}")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
