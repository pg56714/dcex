## 0.44.2 (2026-12-25)

### Fix

- let the derivatives executions stream subscribe
- drop trailing zeros from order prices and sizes
- keep the private WebSocket login valid when the local clock is slow
- sign query values with special characters as they are sent
- keep request errors picklable and logging changes local
- print and compare clients created without a product table
- use a random UUID for generated transfer IDs
- never take a spot price or asset ID from a list position
- let existing clients use a refreshed product table
- refuse to sign an order when its market is missing
- keep signed timestamps right after the local clock changes

### Refactor

- sign Ethereum-style requests with k256 and sha3

## 0.44.1 (2026-12-24)

### Fix

- keep the message when a receive is cancelled, and read bursts faster

### Perf

- send WebSocket messages without waiting for earlier acknowledgements

## 0.44.0 (2026-12-24)

### BREAKING CHANGE

- remove the deprecated spot funding endpoints
- remove deprecated and undocumented endpoints
- align every exchange with its December docs
- remove integration
- add the OTC, Prime settlement and Pay APIs and the account-wide PnL preference
- add P2P, tax and broker APIs, Lighter ECDSA keys and Kraken option IV simulation
- make documented optional parameters optional and drop the ones exchanges retired
- raise FailedRequestError from public requests on every exchange
- check paging, time ranges and order lists before sending and accept every documented filter
- follow the exchanges' November change logs
- add Aster Chain, Binance margin streams and the new Extended referral routes
- follow the exchanges' API changes since October
- remove retired Aster prediction and Binance loan and mining routes

### Feat

- add spot collateral, interest and loan settlement endpoints
- add the Custody v0 API
- add institutional, stock, option, securities lending, broker and VIP endpoints
- add the REST endpoints and WebSocket streams exchanges documented since October

### Fix

- reject invalid paging values, zero order sizes and reversed time ranges before sending
- keep batch results, nonces and WebSocket reads correct across reconnects and concurrent calls

## 0.43.1 (2026-11-15)

### Perf

- look up an order's market and fee together and reuse the market

## 0.43.0 (2026-11-15)

### Feat

- publish abi3 wheels and add arm64 Linux and Intel macOS builds

### Fix

- send WebSocket pings and subscriptions while a receive waits

### Perf

- decode large responses faster
- share the first server time sync between concurrent signed requests
- request each exchange's product table endpoints concurrently
- sign secp256k1 in constant time with projective arithmetic
- share product tables, index symbol lookups and cache schema patterns
- defer IPython, asyncio and signature inspection at import

## 0.42.1 (2026-10-31)

### Fix

- connect WebSocket on port 443 and skip login notices
- replace starknet-crypto with in-house Stark signing
- upgrade hmac, sha2, ed25519-dalek and tokio-tungstenite
- upgrade pyo3 to 0.30 and refresh Rust and Python locks

### Refactor

- use built-in keccak256 and drop sha3

## 0.42.0 (2026-10-14)

### BREAKING CHANGE

- remove integration

### Feat

- edit Extended orders by replacement with cancel_id

### Fix

- reject FOK on Aster spot orders before sending
- send BingX spot cancel-replace mode as cancelReplaceMode

## 0.41.0 (2026-10-12)

### BREAKING CHANGE

- remove Bybit leveraged token endpoints

### Feat

- add BingX coin-margined contracts to the product table

### Fix

- release Python for Rust core changes the wheel compiles
- send a User-Agent and keep the cause of HTTP failures

## 0.40.0 (2026-10-11)

### BREAKING CHANGE

- remove aliases, dead code and silently dropped parameters
- align 14 exchanges with their latest official docs

### Feat

- load selected Hyperliquid perp DEXs in parallel

## 0.39.0 (2026-10-10)

### BREAKING CHANGE

- reject parameters an endpoint does not document

### Fix

- stop sending symbolStatus to the recent trades endpoint

### Refactor

- remove unused Bitget, Hyperliquid and Lighter helpers

## 0.38.0 (2026-10-09)

### BREAKING CHANGE

- name dated futures BASE-QUOTE-YYMMDD-FUTURES on every exchange
- accept only official parameter names
- Hyperliquid REST requests are POST-only
- drop legacy WebSocket options for Lighter, Bitget and OKX

### Feat

- expose the full contract list alongside the documented one

## 0.37.0 (2026-10-09)

### BREAKING CHANGE

- remove MEXC private WebSocket constructor aliases

### Fix

- map unified Ondo perp symbols on WebSocket streams and add perp top-of-book and funding helpers

## 0.36.3 (2026-10-08)

### Fix

- align typed wrapper signatures with dispatch and prove Rust and Python reach the same methods

## 0.36.2 (2026-10-05)

### Fix

- correct private read endpoints found by the live read-only smoke run

## 0.36.1 (2026-10-04)

### Fix

- send keys for Binance market-data routes, sign authenticated KuCoin, OKX and Bybit reads, drop UTA-rejected Bitget classic routes and validate Bitget UTA intervals

## 0.36.0 (2026-10-04)

### BREAKING CHANGE

- resolve market and native symbols from official data and drop Bitget classic APIs rejected for UTA
- make Bitget UTA-only

### Fix

- accept only IOC or POC for BingX spot cancel-replace and treat Kraken FOK precheck as unfilled
- report every exchange error as '{Exchange} API Error: [code] message (HTTP status)'
- reject unsupported order flags and validate amend and batch params

## 0.35.0 (2026-09-30)

### BREAKING CHANGE

- remove legacy aliases and resolve clippy arity warnings

### Fix

- use snake_case margin_coin in Bitget read-only examples
- make shifted generated client constructors keyword-only
- require keywords for shifted Python argument slots
- normalize spot stream symbols, log skipped rows and update support docs

### Refactor

- remove obsolete source layout guard tooling

## 0.34.0 (2026-09-30)

### Feat

- support observed public spot streams and clarify trading scope
- expand endpoint coverage and document remaining gaps
- expand endpoint wrappers and regression coverage
- expand trading and risk endpoint coverage

### Fix

- retain comma-separated cancellation IDs after normalization
- preserve declared array inputs and documented wire formats
- omit blank optional attached order fields
- enforce remaining algo and convenience order decimal bounds
- share schema output ownership and detect unmarked orphans
- validate inputs and fund owners, harden checks and add Ondo spot data
- validate attached orders and enforce fund dispatch ownership
- align numeric wire contracts and fund ownership
- preserve signed peg offsets and canonical alias contracts
- cover leverage fields and verify signed wire inputs
- complete numeric contracts and strengthen audit checks
- restore attached orders and batch decimal contracts
- scope decimal rules to explicit endpoint schemas
- preserve exact coin swap attached prices
- require explicit position sides and repair documentation checks
- enforce order safety and reconcile endpoint coverage
- complete endpoint coverage and reconcile inventory
- address endpoint audit findings and expand regression coverage

### Refactor

- name regression tests and coverage records by behavior
- move bridge commitment into withdrawal modules
- consolidate remaining same-prefix error helpers
- enforce dispatch ownership across exchange modules
- unify private dispatch and enforce exchange layout
- align Arcus clients with standard HTTP modules
- standardize fund movement and batch modules
- unify schema validation and lossless numeric encoding
- organize exchange modules and schemas by domain

## 0.33.0 (2026-09-25)

### Feat

- add USD-M futures order book wrappers
- add spot wallet read endpoints
- add trading lifecycle and market data endpoints
- add coin futures, convert, and risk-control APIs
- expand advanced exchange trading surfaces
- normalize listed options in product tables
- expand Bybit RFQ, finance, and Launchpool workflows
- add cross-exchange finance and subaccount workflows
- add Binance finance and subaccount workflows
- expand stock, RFQ, and options trading
- add Arcus spot router and expand exchange wrappers
- add Arcus perpetual REST and WebSocket clients
- add perps REST and WebSocket clients

### Fix

- clarify spot router credentials
- include omitted futures and disambiguate products
- classify stock markets and correct product limits
- complete stock market metadata routing

### Refactor

- simplify credentials and live test settings
- modularize Arcus trading workflows

## 0.32.0 (2026-09-14)

### Feat

- support Robinhood network

## 0.31.0 (2026-07-27)

### Feat

- expand tradfi product discovery

## 0.30.0 (2026-07-26)

### Feat

- support tokenized equity trading

## 0.29.1 (2026-07-25)

### Fix

- align MEXC and OKX API integrations

## 0.29.0 (2026-07-25)

### BREAKING CHANGE

- remove integration following exchange closure

### Fix

- align exchange APIs with current specifications

## 0.28.5 (2026-07-20)

### Fix

- align exchange order APIs with current specs

## 0.28.4 (2026-07-18)

### Fix

- update KuCoin endpoints and MEXC time sync
- align exchange integrations with official APIs
- align exchange integrations with official APIs
- validate Kraken subscriptions and Extended candles
- align exchange product and websocket contracts

## 0.28.3 (2026-07-13)

### Fix

- align binance and bybit private requests

## 0.28.2 (2026-07-12)

### Fix

- align order requests with exchange contracts
- gate releases and validate Bitget strategy orders

## 0.28.1 (2026-07-12)

### Fix

- enforce Binance account query symbols

## 0.28.0 (2026-07-11)

### Feat

- add plan order and market risk endpoints
- expand advanced exchange endpoints
- add unified trading endpoint wrappers
- split exchange fee rate endpoints

### Fix

- align native HTTP test expectations

## 0.27.0 (2026-07-10)

### Feat

- add Extended WebSocket streams
- add Extended exchange support

### Fix

- align Extended order signing with API
- stabilize core benchmark measurements

## 0.26.3 (2026-07-02)

### Fix

- harden live private cleanup and throttling
- harden live stateful cleanup

## 0.26.2 (2026-06-29)

### Fix

- reject non-2xx Gate.io responses
- require API key for listen key requests
- require BitMEX credentials for signed requests

## 0.26.1 (2026-06-29)

### Fix

- send bingx unsigned json body
- align native params and timeout validation

### Refactor

- remove bytes exchange dispatchers
- remove bytes raw exchange bindings

### Perf

- route raw rest requests through native json
- use native json across exchange wrappers
- use native json in binance wrappers
- add native json response bindings

## 0.26.0 (2026-06-28)

### Feat

- add Gate.io wallet transfer python wrapper

### Fix

- allow clippy argument lint for python bindings
- harden native request error paths

## 0.25.0 (2026-06-28)

### Feat

- replace optional params with builders
- align rust endpoint ergonomics with python

### Fix

- remove unsupported kucoin key version usage

## 0.24.2 (2026-06-22)

### Fix

- repair live websocket connectivity

## 0.24.1 (2026-06-22)

### Perf

- avoid redundant websocket json conversion

## 0.24.0 (2026-06-22)

### Feat

- add aster websocket support
- add backpack websocket support
- add lighter websocket support
- add hyperliquid websocket support

## 0.23.0 (2026-06-21)

### Feat

- add kucoin websocket clients
- add bingx websocket clients
- add gateio websocket clients
- add bitmex websocket clients
- add bitmart websocket clients
- add mexc websocket clients
- add kraken websocket clients
- add bitget private websocket client
- add bybit private websocket client
- add okx private websocket client
- add bitget public websocket client
- add bybit public websocket client
- add binance private websocket client
- add okx public websocket client
- add binance public websocket client

### Fix

- harden websocket private auth state

## 0.22.0 (2026-06-20)

### Feat

- migrate aster to rust core
- migrate backpack to rust core
- migrate lighter to rust core
- migrate hyperliquid to rust core
- migrate kucoin to rust core
- migrate bingx to rust core
- migrate gateio to rust core
- migrate BitMEX to Rust core
- migrate BitMart to Rust core
- move MEXC HTTP APIs to Rust
- move Kraken HTTP APIs to Rust
- move Bitget HTTP APIs to Rust
- move OKX HTTP APIs to Rust
- move Bybit APIs to Rust
- move Binance private APIs to Rust
- move shared product table core to Rust
- migrate exchange HTTP APIs to Rust
- add Rust core for Lighter signing

### Fix

- harden live exchange tests
- add dev tools for clean ci sync
- complete native client cleanup
- handle partial hyperliquid spot closes
- split rust release and stabilize native tests
- align migrated exchange parity paths
- preserve Binance native private errors

### Refactor

- move endpoint routing into rust
- require rust native transport
- move product table rows to rust
- remove python http fallback dependencies
- align rust crate layout and tests
- split large shared modules
- split Python native bindings

## 0.21.2 (2026-06-13)

### Fix

- harden exchange stateful tests

## 0.21.1 (2026-06-13)

### Fix

- implement lighter signing in pure python

## 0.21.0 (2026-06-13)

### Feat

- support bitget uta live tests

### Refactor

- remove lighter sdk signing dependency

## 0.20.3 (2026-06-13)

### Fix

- recreate closed hyperliquid async session

## 0.20.2 (2026-06-13)

### Fix

- preserve async client transport state
- preserve sync client transport state
- calculate decimal places accurately
- validate product table exchange names
- align sync and async endpoint signatures

## 0.20.1 (2026-06-12)

### Fix

- preserve request state and query values
- align exchange request handling
- preserve product fetch failures during cleanup
- preserve lookup and test safety semantics
- harden sanitization and product cleanup
- validate managed fetch context first
- require opt-in for stateful test files
- close remaining request lifecycle gaps
- harden exchange request lifecycle
- address cross-exchange review findings
- harden exchange request handling

### Refactor

- remove unused compatibility parameters

## 0.20.0 (2026-06-11)

### Feat

- add Aster exchange support
- add Backpack exchange support

## 0.19.0 (2026-06-08)

### Feat

- add lighter support

## 0.18.0 (2026-06-07)

### Feat

- add mexc exchange support
- add bitget exchange support

## 0.17.0 (2026-06-06)

### Feat

- add kraken exchange support

## 0.16.0 (2026-06-06)

### Feat

- add hyperliquid live coverage
- expose raw response headers

### Refactor

- remove bitmex parsed rate limit state

## 0.15.0 (2026-06-06)

### Feat

- add binance wallet transfer support

### Fix

- validate okx deposit status queries

## 0.14.0 (2026-06-05)

### Feat

- complete bingx support

## 0.13.0 (2026-06-05)

### Feat

- add kucoin transfer and leverage support
- complete kucoin support
- complete okx endpoint coverage

### Fix

- complete gateio live endpoint coverage
- complete bitmex live endpoint coverage
- complete bitmart live endpoint coverage
- harden bybit v5 live workflows

## 0.12.0 (2026-06-01)

### Feat

- add public market sentiment endpoints

### Refactor

- remove high-risk asset operations

## 0.11.0 (2026-06-01)

### Feat

- expand binance trading coverage

## 0.10.1 (2026-06-01)

### Fix

- wrap gateio json decode errors
- raise on JSON decode failure in all remaining HTTP managers
- harden JSON decode and query-string handling in HTTP managers
- address code review findings across builder fee and test infra

## 0.10.0 (2026-05-31)

### Feat

- **trade**: accept OrderSide in order placement across all exchanges
- **enums**: add unified OrderSide enum
- **base**: emit request/error logs across remaining exchanges
- **base**: emit request/error logs, adopt in binance

### Fix

- harden exchange http managers
- align exchange wrappers with api docs
- align live test gating and hyperliquid builder payload

### Refactor

- **product_table**: share query logic between sync and async
- **base**: drop the unused drop_none helper
- **base**: adopt BaseHTTPManager in bitmex and hyperliquid
- **base**: adopt BaseHTTPManager in bybit, okx, bitmart, gateio
- **base**: add shared HTTP manager base, adopt in binance
- **product_table**: derive fetch lists from a central registry

## 0.9.3 (2026-05-30)

### Fix

- **ci**: enforce ruff gates and fix release bump detection

## 0.9.2 (2025-11-05)

### Fix

- **ptm**: remove unnecessary fields and sync async code to sync version

## 0.9.1 (2025-11-05)

### Fix

- **ci**: update workflow

## 0.9.0 (2025-11-05)

### Feat

- add hyperliquid exchange support
- **zoomex**: initial implementation

## 0.8.0 (2025-11-03)

### Feat

- add kucoin exchange async spot support

## 0.7.0 (2025-11-03)

### Feat

- add bingx exchange async swap support
- add gate exchange support
- add bitmex exchange support

### Fix

- remove trailing whitespace

## 0.6.1 (2025-11-02)

### Fix

- **ci**: update release workflow

## 0.6.0 (2025-11-02)

### Feat

- add bitmart exchange support

## 0.5.0 (2025-11-02)

### Feat

- add bybit exchange support

### Fix

- **ci**: update release workflow

## 0.4.1 (2025-11-01)

### Fix

- **ci**: update release workflow

## 0.4.0 (2025-11-01)

### Feat

- **ascendex**: initial implementation
- add binance exchange support (api, fapi)

## 0.3.4 (2025-10-29)

### Fix

- **ci**: update release workflow

## 0.3.3 (2025-10-29)

### Fix

- **ci**: update release workflow

## 0.3.2 (2025-10-29)

### Fix

- **ci**: update release workflow

## 0.3.1 (2025-10-29)

### Fix

- **ci**: update release workflow

## 0.3.0 (2025-10-28)

### Fix

- **ci**: update release workflow
- **ci**: correct tag prefix in release workflow

## 0.2.1 (2025-10-28)

### Fix

- **ci**: add v prefix to tag_name

## 0.2.0 (2025-10-28)

### Feat

- add okx exchange support
