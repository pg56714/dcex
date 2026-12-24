# dcex - DEX & CEX trading library

**English** | [繁體中文](README.zh_tw.md)

dcex is a Rust-backed crypto exchange API library with synchronous and asynchronous Python clients and a standalone Rust crate. It covers market data, account queries, order APIs, and public and private WebSocket streams for centralized exchanges (Binance, Bybit, OKX, Bitget, Kraken, BingX) and decentralized perpetual exchanges (Hyperliquid, Lighter, Backpack, Aster, Extended, Ondo, Arcus).

**Broker codes:** dcex does not set or attach a broker code or broker tag by default. You can specify one explicitly when the exchange API supports it.

> Forked from [krex](https://github.com/kairosresearchio/krex), a simplified version of the [ccxt](https://github.com/ccxt/ccxt) Python library.

[![Python](https://img.shields.io/badge/python-3.12%2B-blue.svg)](https://python.org)
[![Rust](https://img.shields.io/badge/rust-2024-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![PyPI](https://img.shields.io/pypi/v/dcex)](https://badge.fury.io/py/dcex)
[![Crates.io](https://img.shields.io/crates/v/dcex)](https://crates.io/crates/dcex)
[![Ask DeepWiki](https://img.shields.io/badge/Ask-DeepWiki-blue)](https://deepwiki.com/pg56714/dcex)

## Installation

Python:

```sh
pip install dcex
# or, in a uv-managed project:
uv add dcex
```

Rust:

```sh
cargo add dcex
```

## Key features

- Synchronous and asynchronous Python HTTP clients, plus public and private WebSocket clients.
- HTTP, WebSocket, and signing APIs for direct use from Rust.
- A Product Table Manager (PTM) that normalizes exchange symbols and trading specifications.
- Support for multiple CEX and DEX platforms; available endpoints vary by exchange.

### Compared with ccxt

[ccxt](https://github.com/ccxt/ccxt) offers one unified API across 100+ exchanges. dcex covers fewer exchanges and keeps each exchange's own endpoints instead:

- Exchange-native methods and parameters, with coverage tracked endpoint by endpoint against the official docs.
- Signing, serialization and response validation run in Rust, including DEX signing for Hyperliquid, Lighter and Extended.
- The same core is available from Python (sync and async) and Rust.
- Normalized symbols (`BTC-USDT-SWAP`) and trading specifications through the Product Table Manager.

Documented withdrawal, market-maker and partner endpoints are in scope; current coverage and specification gaps are recorded in the endpoint ledger. API withdrawals have no second confirmation; they execute on submit. Trading API keys should not have withdrawal permission. PTM includes listed options from Binance, Bybit, and OKX; option trading remains exchange-specific.

## Supported exchanges

| Exchange | HTTP Sync | HTTP Async | WS Public | WS Private |
| --- | --- | --- | --- | --- |
| Binance | Yes | Yes | Yes | Yes |
| Bybit | Yes | Yes | Yes | Yes |
| OKX | Yes | Yes | Yes | Yes |
| Bitget | Yes | Yes | Yes | Yes |
| Kraken | Yes | Yes | Yes | Yes |
| BingX | Yes | Yes | Yes | Yes |
| Hyperliquid | Yes | Yes | Yes | Yes |
| Lighter (Mainnet + Robinhood) | Yes | Yes | Yes | Yes |
| Backpack | Yes | Yes | Yes | Yes |
| Aster | Yes | Yes | Yes | Yes |
| Extended | Yes | Yes | Yes | Yes |
| Ondo | Yes | Yes | Yes | Yes |
| Arcus | Yes | Yes | Yes | Yes |

Bitget began migrating accounts to UTA on 2026-09-15. dcex covers the UTA account and trading endpoints, plus the classic public market-data, tax and institutional-loan endpoints that still work. Use a UTA account for trading. See the [official UTA upgrade guide](https://www.bitget.com/docs/classic/uta-api-upgrade-guide) and [account settings](https://www.bitget.com/docs/catalog/account/account-settings).

Private WebSocket support includes authenticated or address-scoped user-data streams. Trading WebSocket APIs are available for Binance, Bybit, Bitget, OKX, Kraken Spot and Kraken Derivatives; Hyperliquid and Lighter accept signed actions, and Arcus provides signed request construction. Kraken Derivatives streams and trades over the Unified WebSocket (`dcex.ws.kraken.UnifiedPublicClient`, `UnifiedPrivateClient` and `UnifiedLevel3Client`), which takes a Kraken API key and a `GetWebSocketsToken` token rather than a Derivatives API key. Lighter Mainnet and Robinhood use separate credential profiles; select the network per client (Mainnet is the default); see [.env.example](.env.example) and the [Lighter examples](examples/async/lighter_private_readonly.py). Ondo Spot trading, transfers and balances use the `*_spot_*` methods (for example `place_spot_order`, `amend_spot_order`, `cancel_spot_order` and `get_spot_balances`) and the Spot WebSocket channels; the perpetual order methods reject a `-SPOT` symbol locally without sending a request. Binance announcements and prediction-trading topics use the signed `dcex.ws.binance.TopicClient`.

[Endpoint coverage, limitations and verification](docs/endpoint-audit.md).

## Python quick start

Synchronous HTTP:

```python
import dcex

client = dcex.binance()
print(client.get_klines(product_symbol="BTC-USDT-SWAP", interval="1m"))
```

Asynchronous HTTP:

```python
import asyncio
import dcex.async_support as dcex

async def main():
    client = await dcex.binance()
    try:
        print(await client.get_klines(product_symbol="BTC-USDT-SWAP", interval="1m"))
    finally:
        await client.close()

asyncio.run(main())
```

Additional profiles cover Binance Alpha and Kraken Spot V1. Bitget SBE returns raw binary frames for caller-side decoding.

Public WebSocket:

```python
import asyncio
from dcex.ws import binance

async def main():
    async with binance.public() as ws:
        await ws.subscribe_agg_trades("BTC-USDT-SPOT")
        print(await ws.recv())

asyncio.run(main())
```

## Product Table Manager

PTM maps normalized `product_symbol` values, such as `BTC-USDT-SWAP`, to exchange-native `exchange_symbol` values and exposes trading metadata. Clients use this mapping where applicable.

| Product | `product_symbol` | Example |
| --- | --- | --- |
| Spot | `BASE-QUOTE-SPOT` | `BTC-USDT-SPOT` |
| Perpetual | `BASE-QUOTE-SWAP` | `BTC-USDT-SWAP` |
| Dated futures | `BASE-QUOTE-YYMMDD-FUTURES` (UTC delivery date) | `BTC-USD-261225-FUTURES` |

| Fields | Meaning |
| --- | --- |
| `exchange`, `product_symbol`, `exchange_symbol` | Exchange and normalized/native symbols |
| `product_type`, `exchange_type` | Normalized and exchange-specific market types |
| `base_currency`, `quote_currency` | Product currencies |
| `price_precision`, `size_precision` | Price and size increments |
| `min_size`, `min_notional` | Minimum size and notional |
| `size_per_contract` | Contract multiplier |

Binance and BingX coin-margined contracts sit in their own `exchange` namespaces, `binance_coinm` and `bingx_coinm` (for example `BTC-USD-SWAP`), so they never collide with USDT-margined products; their coin-margined methods resolve symbols there.

```python
from dcex.product_table.manager import ProductTableManager

table = ProductTableManager.get_instance("binance")
print(table.get_exchange_symbol("binance", "BTC-USDT-SWAP"))
print(table.get_product_symbol("binance", "BTCUSDT", product_type="swap"))
print(table.rows()[0])
```

A table is loaded once per process and shared by the clients of that exchange; the sync and async packages each have their own. It does not update by itself. `refresh()` loads it again, and every client that uses the table then knows the new symbols, without being created again. A refresh that fails leaves the table as it was. In the async package, `get_instance` and `refresh` are awaited.

```python
table.refresh()  # after a new listing

everything = ProductTableManager.get_instance()
everything.refresh("bybit")  # the other exchanges keep their rows
```

A WebSocket client takes the manager itself, `ws.set_product_table(table)`, and then follows its refreshes too.

Hyperliquid loads its first perp DEX, spot and every builder-deployed (HIP-3) perp DEX by default. Pass `perp_dexs` to load only the builder DEXs you trade; names come from `get_perp_dexs`, unknown names are rejected, and asset ids stay the same as with the full table:

```python
from dcex.hyperliquid import Client

client = Client(perp_dexs=["xyz"])
table = ProductTableManager.get_instance("hyperliquid", perp_dexs=["xyz"])
```

## Batch results

dcex raises `FailedRequestError` when the exchange's response says the request failed: a top-level error code or status, OKX's batch codes `1` (every item failed) and `2` (some items failed), or a Hyperliquid order, cancel or modify action whose statuses contain an `error`. For a partly failed OKX or Hyperliquid batch, `response_data` keeps every item's result, so you can see which items went through. When the exchange accepts a batch and reports each item separately (Bybit `retExtInfo`, Bitget, BingX, Kraken, Aster, Backpack, Lighter, Ondo, Arcus), the response comes back unchanged and each item has to be checked. Binance futures and options batches return `{"ok": [...], "errors": [...]}`, each entry holding the item's `index` and `response`.

## Lighter nonces

Every Lighter transaction method accepts `nonce`. Without it, dcex asks the exchange for the next nonce, which costs one request per transaction; within a process, such transactions on one API key go out one at a time, so two concurrent calls never sign the same nonce. Trading systems usually keep the nonce themselves:

- Read the starting value once per API key with `get_next_nonce(api_key_index=...)`.
- Increment it locally and pass `nonce=` with each transaction, holding a lock if several tasks share the key.
- After a failed transaction or a nonce error, read `get_next_nonce` again; a rejected transaction may not consume its nonce.
- Give each process its own `api_key_index` so their nonces never collide.

## Lighter API keys

`api_private_key` takes a 32-byte secp256k1 ECDSA key, the kind the official Lighter SDKs now create, or a legacy 40-byte Schnorr key; dcex signs with the scheme that the key length indicates. Lighter accepts ECDSA keys on testnet only for now, so mainnet accounts keep a Schnorr key until Lighter enables ECDSA there. To install a new key on an API key index:

1. Build the L1 message with `change_api_key_message(new_pubkey=..., nonce=..., api_key_index=..., expired_at=...)`. An ECDSA key's message includes `expired_at` (Unix milliseconds), so it is required.
2. Sign the message with the account's L1 wallet (`personal_sign`).
3. Call `change_api_key_signed(new_pubkey, l1_signature, nonce, api_key_index=..., expired_at=...)` from a client configured with the new private key for that index, because Lighter checks the transaction against the key it installs.

## Kraken Custody

Kraken Custody methods (`get_custody_*`, `create_custody_*` and `review_custody_task`) sign with a Custody API user's key; pass that key as `spot_api_key` and `spot_api_secret`. An administrator requests the API user in the Custody application, and it exists once the admin quorum approves the request. `create_custody_task` only raises an approval task: its instructions, such as a withdrawal or a transfer to spot, execute once the vault's quorum approves the task, and `review_custody_task(decision="approve")` can be the approval that completes it. Timestamps are RFC 3339 UTC strings with the `Z` offset, IIBANs keep their spaces (`"ABCD EFGH IJKL MNOP"`), and list filters such as `vault_ids` send one query key per value. `get_custody_assets` needs no credentials.

## WebSocket keepalive and reconnects

WebSocket clients do not reconnect on their own or send heartbeats on a timer; the caller runs both.

- Keep `recv()` running: ping frames from the exchange, and BingX's heartbeats (the text `Ping`, and `{"ping": ..., "time": ...}` on Spot), are answered while `recv()` reads.
- Where the exchange expects the client to send heartbeats, call `ping()` on a timer, for example: OKX before 30 seconds pass without a message, Bitget every 30 seconds, Bybit every 20 seconds, Binance topic streams every 30 seconds, and Hyperliquid when a subscription can stay quiet for 60 seconds. The exchange's documentation gives the rule for the others. In Python, `ping()` can run in another task while `recv()` waits. `recv()` skips the text `pong` that OKX and Bitget send back; other replies arrive as events.
- `recv()` raises `RuntimeError` when nothing arrives within the client's `timeout` (10 seconds by default). The connection stays open, so call `recv()` again.
- A dropped connection makes `recv()` raise; an `async for` loop over the client ends when the exchange closes it. Call `connect()` to open a new connection: it logs in again, or creates a new listen key or token, but starts without subscriptions, so subscribe again. Exchanges also close long-lived connections on purpose; Binance does after 24 hours.
- Listen keys (Binance, Aster and BingX private streams) expire 60 minutes after the last renewal; call `keep_alive()` about every 30 minutes.

## More examples and development

Runnable examples are in [Python sync](examples/sync), [Python async and WebSocket](examples/async), and [Rust](crates/dcex/examples). They focus on public data or read-only account queries. Private HTTP examples require credentials; private stream examples require credentials or a user address.

```sh
uv run python examples/sync/binance_public.py
uv run python examples/async/binance_ws_public.py
cargo run -p dcex --example binance_ws_public
```

For direct Rust usage, see the [crate README](crates/dcex/README.md). The default test suite runs offline with `uv run pytest`; live suites are opt-in. See the [contributing guide](.github/CONTRIBUTING.md) for development and testing details.

This project uses the [MIT License](LICENSE); see the [third-party notices](THIRD_PARTY_NOTICES.md) for additional licenses.
