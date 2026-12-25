"""
Arcus Spot round trip on Robinhood Chain: buy a stock token with USDG, then sell it back.

The tests run it on testnet; scripts/live/arcus_spot_mainnet.py reuses the steps on mainnet.
Arcus Spot has no resting order to cancel, so the only full check of submit_signed_quote is a
trade that settles; on testnet it costs nothing. The test wallet must be a new one that holds
no real funds. Signing needs eth-account, which is not a project dependency:

    uv run --no-sync --with eth-account --with certifi pytest <test> -m "live and stateful"

Sources: https://docs.arcus.xyz/guides/spot-quickstart.md and
https://docs.arcus.xyz/concepts/spot-router.md (2026-12-25).
"""

import asyncio
import importlib
import inspect
import json
import os
import ssl
import time
import urllib.request
from dataclasses import dataclass
from typing import Any, NoReturn

import pytest
from dotenv import load_dotenv

KEY_NAME = "ARCUS_TESTNET_PRIVATE_KEY"
PERMIT2 = "0x000000000022D473030F116dDEE9F6B43aC78BA3"
SPEND = 10_000_000  # 10 test USDG at 6 decimals
MINT = 100_000_000
SLIPPAGE_BPS = 100
# The testnet maker signs amounts as floats; one rounded down reverts with QuoteMismatch.
FLOAT_SAFE_STEP = 10**9
PERMIT_TYPES = {
    "Permit": [
        {"name": "owner", "type": "address"},
        {"name": "spender", "type": "address"},
        {"name": "value", "type": "uint256"},
        {"name": "nonce", "type": "uint256"},
        {"name": "deadline", "type": "uint256"},
    ]
}


@dataclass(frozen=True)
class Network:
    """One Robinhood Chain network with the tokens the round trip trades."""

    chain_id: int
    rpc_url: str
    cash: str
    stock: str
    testnet: bool


TESTNET = Network(46630, "https://rpc.testnet.chain.robinhood.com", "mUSDG", "TSLA", True)
MAINNET = Network(4663, "https://rpc.mainnet.chain.robinhood.com", "USDG", "AAPL", False)


def stop(reason: str) -> NoReturn:
    pytest.fail(f"arcus spot: {reason}", pytrace=False)


async def value_of(result: Any) -> Any:
    """Return a sync result, or await an async one."""
    return await result if inspect.isawaitable(result) else result


def word(value: int | str) -> str:
    """One 32-byte ABI word for an address or an unsigned integer."""
    return (value[2:].lower() if isinstance(value, str) else f"{value:x}").zfill(64)


class Chain:
    """The few JSON-RPC calls the round trip needs beside dcex."""

    def __init__(self, network: Network) -> None:
        self.network = network
        certifi = pytest.importorskip("certifi", reason="run with uv --with certifi")
        self.context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
        self.context.load_verify_locations(certifi.where())

    def rpc(self, method: str, *params: object) -> Any:
        body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
        request = urllib.request.Request(
            self.network.rpc_url,
            body.encode(),
            {"Content-Type": "application/json", "User-Agent": "dcex-tests"},
        )
        with urllib.request.urlopen(request, timeout=20, context=self.context) as response:
            answer = json.load(response)
        if "error" in answer:
            stop(f"{method} failed: {answer['error'].get('message', '')[:160]}")
        return answer["result"]

    def read(self, to: str, selector: str, *words: int | str) -> str:
        data = selector + "".join(map(word, words))
        return self.rpc("eth_call", {"to": to, "data": data}, "latest")

    def number(self, to: str, selector: str, *words: int | str) -> int:
        return int(self.read(to, selector, *words), 16)

    def check_network(self) -> None:
        if int(self.rpc("eth_chainId"), 16) != self.network.chain_id:
            stop("the RPC endpoint serves another chain")

    def token_name(self, token: str) -> str:
        raw = bytes.fromhex(self.read(token, "0x06fdde03")[2:])
        return raw[64 : 64 + int.from_bytes(raw[32:64], "big")].decode()


def sign_typed(account: Any, message: dict[str, Any]) -> Any:
    from eth_account.messages import encode_typed_data  # pyright: ignore[reportMissingImports]

    return account.sign_message(encode_typed_data(full_message=message))


def hex_word(value: int) -> str:
    return f"0x{value:064x}"


def permit_for(chain: Chain, account: Any, token: str, amount: int) -> list[dict[str, Any]] | None:
    """An EIP-2612 permit to Permit2, or None when the allowance already covers the amount."""
    if chain.number(token, "0xdd62ed3e", account.address, PERMIT2) >= amount:
        return None
    deadline = int(time.time()) + 1800
    signed = sign_typed(
        account,
        {
            "types": PERMIT_TYPES,
            "primaryType": "Permit",
            "domain": {
                "name": chain.token_name(token),
                "version": "1",
                "chainId": chain.network.chain_id,
                "verifyingContract": token,
            },
            "message": {
                "owner": account.address,
                "spender": PERMIT2,
                "value": amount,
                "nonce": chain.number(token, "0x7ecebe00", account.address),
                "deadline": deadline,
            },
        },
    )
    return [
        {
            "token": token,
            "value": str(amount),
            "deadline": str(deadline),
            "v": signed.v,
            "r": hex_word(signed.r),
            "s": hex_word(signed.s),
        }
    ]


def check_quote(
    quote: dict[str, Any], chain_id: int, owner: str, sell: str, buy: str, amount: int
) -> int:
    """Sign only what was asked for; returns the least amount the trade may deliver."""
    signed = quote["toSign"]
    witness = signed["message"]["witness"]
    asked = {
        "chain": (int(signed["domain"]["chainId"]), chain_id),
        "permit2": (signed["domain"]["verifyingContract"].lower(), PERMIT2.lower()),
        "taker": (witness["taker"].lower(), owner.lower()),
        "sell token": (witness["takerSellToken"].lower(), sell.lower()),
        "buy token": (witness["takerBuyToken"].lower(), buy.lower()),
        "sell amount": (int(witness["sellAmount"]), amount),
        "permitted token": (signed["message"]["permitted"]["token"].lower(), sell.lower()),
        "permitted amount": (int(signed["message"]["permitted"]["amount"]), amount),
    }
    wrong = [name for name, (got, wanted) in asked.items() if got != wanted]
    if wrong:
        stop(f"the quote to sign has a different {', '.join(wrong)}; nothing was signed")
    return int(witness["minBuyAmount"])


async def signed_trade(
    client: Any,
    chain: Chain,
    account: Any,
    sell: str,
    buy: str,
    amount: int,
) -> tuple[dict[str, Any], int]:
    """Quote through dcex, sign it, and build the submit body; nothing is sent."""
    permits = permit_for(chain, account, sell, amount)
    quotes = await value_of(
        client.get_quote(sell, buy, str(amount), account.address, slippage_bps=SLIPPAGE_BPS)
    )
    quote = next(row for row in quotes["all"] if row["venue"] == "arcus")
    least = check_quote(quote, chain.network.chain_id, account.address, sell, buy, amount)
    signature = "0x" + sign_typed(account, quote["toSign"]).signature.hex().removeprefix("0x")
    body = client.build_signed_quote(quote, account.address, signature, permits=permits)
    return await value_of(body), least


async def settle(client: Any, body: dict[str, Any]) -> tuple[str, str]:
    """
    Submit once and wait; returns the hash and why it failed ("" when it settled).

    A trade whose result stays unknown stops the run, so it is never submitted again.
    """
    tx_hash = (await value_of(client.submit_signed_quote(body)))["txHash"]
    status = ""
    for _ in range(45):
        await asyncio.sleep(2)
        answer = await value_of(client.get_status(tx_hash))
        status = answer["status"]
        if status == "confirmed":
            return tx_hash, ""
        if status == "failed":
            return tx_hash, answer.get("reason") or "failed"
    stop(f"trade {tx_hash} is still {status or 'unknown'}; check it before trading again")


async def trade(
    client: Any, chain: Chain, account: Any, sell: str, buy: str, amount: int
) -> tuple[int, str]:
    """Trade once and check both balances; returns what arrived and why it failed, if it did."""
    before = [await token_balance(client, token) for token in (sell, buy)]
    body, least = await signed_trade(client, chain, account, sell, buy, amount)
    tx_hash, failure = await settle(client, body)
    after = before
    for _ in range(10):  # The RPC node may answer from just before the trade.
        after = [await token_balance(client, token) for token in (sell, buy)]
        if failure or (before[0] - after[0] == amount and after[1] - before[1] >= least):
            break
        await asyncio.sleep(1)
    else:
        stop(f"balances after {tx_hash} do not match the signed quote")
    if failure and after != before:
        stop(f"{tx_hash} failed with {failure} but the balances changed")
    return after[1] - before[1], f"{failure} in {tx_hash}" if failure else ""


async def token_addresses(client: Any, network: Network) -> tuple[str, str]:
    listed = await value_of(client.get_tokens())
    rows = listed if isinstance(listed, list) else listed["tokens"]
    address = {row["symbol"]: row["address"] for row in rows}
    return address[network.cash], address[network.stock]


async def token_balance(client: Any, token: str) -> int:
    return int((await value_of(client.get_token_balance(token)))["balance"])


async def ensure_cash(client: Any, chain: Chain, account: Any, cash: str) -> None:
    """Mint test USDG when the wallet is short; the only step that needs testnet ETH."""
    if await token_balance(client, cash) >= SPEND:
        return
    price = 2 * int(chain.rpc("eth_gasPrice"), 16)
    data = "0x40c10f19" + word(account.address) + word(MINT)
    estimate = chain.rpc("eth_estimateGas", {"from": account.address, "to": cash, "data": data})
    gas = int(estimate, 16) * 3 // 2
    if int((await value_of(client.get_native_balance()))["balance"]) < price * gas:
        pytest.skip(f"send a little Robinhood Chain testnet ETH to {account.address} first")
    signed = account.sign_transaction(
        {
            "chainId": chain.network.chain_id,
            "nonce": int(chain.rpc("eth_getTransactionCount", account.address, "pending"), 16),
            "to": cash,
            "value": 0,
            "data": data,
            "gas": gas,
            "gasPrice": price,
        }
    )
    raw = "0x" + signed.raw_transaction.hex().removeprefix("0x")
    tx_hash = chain.rpc("eth_sendRawTransaction", raw)
    for _ in range(30):
        await asyncio.sleep(2)
        receipt = chain.rpc("eth_getTransactionReceipt", tx_hash)
        if receipt:
            if int(receipt["status"], 16) != 1:
                stop(f"minting test USDG failed in {tx_hash}")
            return
    stop(f"minting test USDG is unconfirmed: {tx_hash}")


def spot_client(mode: str, address: str, network: Network) -> Any:
    package = "dcex.async_support" if mode == "async" else "dcex"
    module = importlib.import_module(f"{package}.arcus.spot")
    return module.SpotClient(testnet=network.testnet, wallet_address=address, timeout=20)


async def run_spot_round_trip(mode: str) -> None:
    load_dotenv()
    key = os.getenv(KEY_NAME)
    if not key:
        pytest.skip(f"set {KEY_NAME} to the key of a new wallet without real funds")
    eth_account = pytest.importorskip("eth_account", reason="run with uv --with eth-account")
    account = eth_account.Account.from_key(key)
    if account.address.lower() == (os.getenv("ARCUS_ADDRESS") or "").lower():
        stop(f"{KEY_NAME} is the mainnet wallet; use a new wallet without real funds")
    chain = Chain(TESTNET)
    chain.check_network()
    client = spot_client(mode, account.address, TESTNET)
    if hasattr(client, "async_init"):
        await client.async_init()
    try:
        cash, stock = await token_addresses(client, TESTNET)
        await ensure_cash(client, chain, account, cash)
        amount = SPEND
        for sell, buy in ((cash, stock), (stock, cash)):
            received, failure = await trade(client, chain, account, sell, buy, amount)
            if failure:
                stop(f"trade failed: {failure}")
            amount = received - received % FLOAT_SAFE_STEP
    finally:
        await value_of(client.close())
