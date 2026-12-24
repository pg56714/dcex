# dcex — DEX 與 CEX 交易函式庫

[English](README.md) | **繁體中文**

dcex 是以 Rust 為核心的加密貨幣交易所 API 函式庫，提供 Python 同步／非同步介面及可直接使用的 Rust crate。它涵蓋市場資料、帳戶查詢、訂單 API 與公開／私人 WebSocket 資料流，支援中心化交易所（Binance、Bybit、OKX、Bitget、Kraken、BingX）與去中心化永續合約交易所（Hyperliquid、Lighter、Backpack、Aster、Extended、Ondo、Arcus）。

**Broker code：**dcex 不預設或自動附加 broker code、broker tag。若交易所 API 支援相關欄位，可由呼叫端明確指定。

> 本專案衍生自 [krex](https://github.com/kairosresearchio/krex)；krex 是 [ccxt](https://github.com/ccxt/ccxt) Python 函式庫的簡化版本。

[![Python](https://img.shields.io/badge/python-3.12%2B-blue.svg)](https://python.org)
[![Rust](https://img.shields.io/badge/rust-2024-orange.svg)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![PyPI](https://img.shields.io/pypi/v/dcex)](https://badge.fury.io/py/dcex)
[![Crates.io](https://img.shields.io/crates/v/dcex)](https://crates.io/crates/dcex)
[![Ask DeepWiki](https://img.shields.io/badge/Ask-DeepWiki-blue)](https://deepwiki.com/pg56714/dcex)

## 安裝

Python：

```sh
pip install dcex
# 或在使用 uv 管理的專案中：
uv add dcex
```

Rust：

```sh
cargo add dcex
```

## 主要功能

- Python 同步與非同步 HTTP 客戶端，以及公開與私人 WebSocket 客戶端。
- 可直接用於 Rust 專案的 HTTP、WebSocket 與簽章實作。
- Product Table Manager（PTM）統一交易所商品代號與交易規格。
- 支援多個 CEX 與 DEX；實際可用的端點依交易所而異。

### 與 ccxt 的差異

[ccxt](https://github.com/ccxt/ccxt) 以單一統一 API 支援 100 多家交易所。dcex 支援的交易所較少，但保留各交易所原生端點：

- 使用交易所原生方法與參數，並逐一對照官方文件追蹤端點覆蓋。
- 簽章、序列化與回應驗證在 Rust 中執行，包含 Hyperliquid、Lighter 與 Extended 的 DEX 簽章。
- 同一套核心可從 Python（同步與非同步）與 Rust 使用。
- 透過 Product Table Manager 提供統一商品代號（`BTC-USDT-SWAP`）與交易規格。

官方提款、做市商與合作夥伴端點均納入範圍；實作覆蓋與規格缺口以端點清冊為準。API 提款沒有第二次確認，送出即執行；建議交易用 API 金鑰不要開啟提款權限。PTM 包含 Binance、Bybit 與 OKX 已上市期權；期權交易仍使用各交易所專屬 API。

## 支援交易所

| 交易所 | 同步 HTTP | 非同步 HTTP | 公開 WS | 私人 WS |
| --- | --- | --- | --- | --- |
| Binance | 支援 | 支援 | 支援 | 支援 |
| Bybit | 支援 | 支援 | 支援 | 支援 |
| OKX | 支援 | 支援 | 支援 | 支援 |
| Bitget | 支援 | 支援 | 支援 | 支援 |
| Kraken | 支援 | 支援 | 支援 | 支援 |
| BingX | 支援 | 支援 | 支援 | 支援 |
| Hyperliquid | 支援 | 支援 | 支援 | 支援 |
| Lighter (Mainnet + Robinhood) | 支援 | 支援 | 支援 | 支援 |
| Backpack | 支援 | 支援 | 支援 | 支援 |
| Aster | 支援 | 支援 | 支援 | 支援 |
| Extended | 支援 | 支援 | 支援 | 支援 |
| Ondo | 支援 | 支援 | 支援 | 支援 |
| Arcus | 支援 | 支援 | 支援 | 支援 |

Bitget 自 2026-09-15 起遷移至 UTA；本函式庫支援 UTA 帳戶與交易端點，以及仍可使用的 classic 公開行情、稅務與機構借貸端點。交易請使用 UTA 帳戶。參閱 [官方 UTA 升級指南](https://www.bitget.com/docs/classic/uta-api-upgrade-guide) 與 [帳戶設定](https://www.bitget.com/docs/catalog/account/account-settings)。

私人 WebSocket 包含需驗證身分或指定地址的使用者資料流；Binance、Bybit、Bitget、OKX、Kraken 現貨與 Kraken 衍生品提供交易 WebSocket；Hyperliquid 與 Lighter 可提交已簽名操作，Arcus 提供簽名請求建立介面。Kraken 衍生品透過 Unified WebSocket（`dcex.ws.kraken.UnifiedPublicClient`、`UnifiedPrivateClient` 與 `UnifiedLevel3Client`）訂閱與交易，使用 Kraken API 金鑰與 `GetWebSocketsToken` token，而非衍生品 API 金鑰。Lighter Mainnet 與 Robinhood 使用不同憑證；可逐一為客戶端選擇網路，預設為 Mainnet；參閱 [.env.example](.env.example) 與 [Lighter 範例](examples/async/lighter_private_readonly.py)。Ondo 現貨交易、轉帳與餘額使用 `*_spot_*` 方法（例如 `place_spot_order`、`amend_spot_order`、`cancel_spot_order` 與 `get_spot_balances`）及現貨 WebSocket 頻道；永續合約下單方法傳入 `-SPOT` symbol 會在本地報錯，不會送出請求。Binance 公告與預測交易主題使用需簽名的 `dcex.ws.binance.TopicClient`。

## Python 快速開始

同步 HTTP：

```python
import dcex

client = dcex.binance()
print(client.get_klines(product_symbol="BTC-USDT-SWAP", interval="1m"))
```

非同步 HTTP：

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

另提供 Binance Alpha 與 Kraken 現貨 V1 介面。Bitget SBE 回傳原始二進位封包，由呼叫端解碼。

公開 WebSocket：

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

PTM 將 `BTC-USDT-SWAP` 這類統一 `product_symbol` 對應到交易所原生 `exchange_symbol`，並提供交易規格；客戶端在適用時會使用此對應。

| 商品 | `product_symbol` | 範例 |
| --- | --- | --- |
| 現貨 | `BASE-QUOTE-SPOT` | `BTC-USDT-SPOT` |
| 永續 | `BASE-QUOTE-SWAP` | `BTC-USDT-SWAP` |
| 到期期貨 | `BASE-QUOTE-YYMMDD-FUTURES`（UTC 交割日） | `BTC-USD-261225-FUTURES` |

| 欄位 | 說明 |
| --- | --- |
| `exchange`、`product_symbol`、`exchange_symbol` | 交易所及統一／原生商品代號 |
| `product_type`、`exchange_type` | 統一及交易所專屬市場類型 |
| `base_currency`、`quote_currency` | 商品幣別 |
| `price_precision`、`size_precision` | 價格及數量增量 |
| `min_size`、`min_notional` | 最小數量及名目金額 |
| `size_per_contract` | 每張合約的乘數 |

Binance 與 BingX 的幣本位合約放在各自的 `exchange` 命名空間 `binance_coinm`、`bingx_coinm`（例如 `BTC-USD-SWAP`），不會和 U 本位商品衝突；幣本位方法會在這裡解析商品代號。

```python
from dcex.product_table.manager import ProductTableManager

table = ProductTableManager.get_instance("binance")
print(table.get_exchange_symbol("binance", "BTC-USDT-SWAP"))
print(table.get_product_symbol("binance", "BTCUSDT", product_type="swap"))
print(table.rows()[0])
```

商品表在每個行程只載入一次，由該交易所的所有客戶端共用；同步與非同步套件各有一份。商品表不會自動更新：呼叫 `refresh()` 會重新載入，使用該表的客戶端隨即認得新的商品代號，不需要重新建立。更新失敗時，原本的商品表維持不變。在非同步套件中，`get_instance` 與 `refresh` 需要 `await`。

```python
table.refresh()  # 有新商品上架後

everything = ProductTableManager.get_instance()
everything.refresh("bybit")  # 其他交易所的資料維持不變
```

WebSocket 客戶端可以直接傳入管理物件：`ws.set_product_table(table)`，之後也會跟著更新。

Hyperliquid 預設載入第一個永續 DEX、現貨，以及所有 builder 部署的（HIP-3）永續 DEX。傳入 `perp_dexs` 可只載入要交易的 builder DEX；名稱取自 `get_perp_dexs`，未知名稱會被拒絕，asset id 與載入完整表時相同：

```python
from dcex.hyperliquid import Client

client = Client(perp_dexs=["xyz"])
table = ProductTableManager.get_instance("hyperliquid", perp_dexs=["xyz"])
```

## 批次結果

交易所的回應表示請求失敗時，dcex 會拋出 `FailedRequestError`：包括頂層錯誤碼或狀態、OKX 批次代碼 `1`（全部失敗）與 `2`（部分失敗），以及 statuses 含 `error` 的 Hyperliquid 下單、撤單或改單操作。OKX 或 Hyperliquid 批次部分失敗時，`response_data` 保留每一筆的結果，可據此確認哪些項目已成功。交易所接受整個批次並逐筆回報結果時（Bybit `retExtInfo`、Bitget、BingX、Kraken、Aster、Backpack、Lighter、Ondo、Arcus），回應會原樣傳回，需逐筆檢查。Binance 期貨與期權批次回傳 `{"ok": [...], "errors": [...]}`，每一筆含該項目的 `index` 與 `response`。

## Lighter nonce

所有 Lighter 交易方法都接受 `nonce`。不帶時，dcex 會向交易所查詢下一個 nonce，每筆交易多一次請求；同一程序內，同一把 API key 的這類交易會逐筆送出，兩個併發呼叫不會簽到同一個 nonce。交易系統通常自行管理 nonce：

- 每個 API key 用 `get_next_nonce(api_key_index=...)` 讀取一次起始值。
- 在本地遞增，每筆交易傳入 `nonce=`；多個 task 共用同一把 key 時要加鎖。
- 交易失敗或出現 nonce 錯誤後，重新讀取 `get_next_nonce`；被拒絕的交易可能不會用掉 nonce。
- 每個程序使用自己的 `api_key_index`，nonce 才不會互相衝突。

## Lighter API 金鑰

`api_private_key` 可以是 32 bytes 的 secp256k1 ECDSA 金鑰（官方 Lighter SDK 現在產生的類型），也可以是舊版 40 bytes 的 Schnorr 金鑰；dcex 會依金鑰長度決定簽名方式。Lighter 目前只在測試網接受 ECDSA 金鑰，主網帳戶在 Lighter 開放 ECDSA 之前仍要使用 Schnorr 金鑰。要在某個 API key index 安裝新金鑰：

1. 用 `change_api_key_message(new_pubkey=..., nonce=..., api_key_index=..., expired_at=...)` 產生 L1 訊息。ECDSA 金鑰的訊息包含 `expired_at`（Unix 毫秒），所以必須提供。
2. 用帳戶的 L1 錢包對訊息做 `personal_sign`。
3. 在已為該 index 設定新私鑰的 client 上呼叫 `change_api_key_signed(new_pubkey, l1_signature, nonce, api_key_index=..., expired_at=...)`，因為 Lighter 會用要安裝的金鑰驗證這筆交易。

## Kraken Custody

Kraken Custody 方法（`get_custody_*`、`create_custody_*` 與 `review_custody_task`）以 Custody API 使用者的金鑰簽章；把這組金鑰傳入 `spot_api_key` 與 `spot_api_secret`。API 使用者由管理員在 Custody 應用程式中申請，管理員法定人數（quorum）核准後才會建立。`create_custody_task` 只會建立待核准的任務：其中的指令（例如提領或轉入現貨帳戶）要等保管庫（vault）的法定人數核准任務後才會執行，而 `review_custody_task(decision="approve")` 可能就是湊滿法定人數的那一票。時間戳記是帶 `Z` 時區標記的 RFC 3339 UTC 字串，IIBAN 保留空格（`"ABCD EFGH IJKL MNOP"`），`vault_ids` 等清單篩選條件每個值各送一個查詢參數。`get_custody_assets` 不需要憑證。

## WebSocket 保活與重新連線

WebSocket 客戶端不會自動重新連線，也不會定時送出心跳；這兩件事由呼叫端負責。

- 持續呼叫 `recv()`：交易所送來的 ping 封包，以及 BingX 的心跳（文字 `Ping`，現貨則是 `{"ping": ..., "time": ...}`），都在 `recv()` 讀取時回應。
- 交易所要求客戶端送心跳時，以計時器呼叫 `ping()`，例如：OKX 在連線滿 30 秒沒有訊息之前、Bitget 每 30 秒、Bybit 每 20 秒、Binance 主題串流每 30 秒；Hyperliquid 的訂閱可能 60 秒沒有訊息時也要送。其他交易所的規定請見各自的文件。在 Python 中，`recv()` 等待時可以從另一個 task 呼叫 `ping()`。OKX 與 Bitget 回覆的文字 `pong` 會被 `recv()` 略過，其他回覆則以事件形式收到。
- 在客戶端的 `timeout`（預設 10 秒）內沒有收到任何訊息時，`recv()` 會拋出 `RuntimeError`；連線仍然開著，再呼叫一次 `recv()` 即可。
- 連線中斷時 `recv()` 會拋出例外；交易所關閉連線時，對客戶端的 `async for` 迴圈會結束。呼叫 `connect()` 開啟新連線：它會重新登入，或建立新的 listen key 或 token，但新連線沒有任何訂閱，需要重新訂閱。交易所也會主動關閉長時間的連線，例如 Binance 在 24 小時後。
- listen key（Binance、Aster 與 BingX 的私人資料流）在最後一次延長後 60 分鐘失效；約每 30 分鐘呼叫一次 `keep_alive()`。

## 更多範例與開發

可執行範例位於 [Python 同步](examples/sync)、[Python 非同步及 WebSocket](examples/async) 與 [Rust](crates/dcex/examples)。範例以公開資料或唯讀帳戶查詢為主；私人 HTTP 範例需憑證，私人資料流範例需憑證或使用者地址。

```sh
uv run python examples/sync/binance_public.py
uv run python examples/async/binance_ws_public.py
cargo run -p dcex --example binance_ws_public
```

直接使用 Rust 的說明見 [crate README](crates/dcex/README.zh_tw.md)。預設測試套件可透過 `uv run pytest` 離線執行；即時測試須自行啟用。開發與測試詳情見[貢獻指南](.github/CONTRIBUTING.md)。

本專案採用 [MIT 授權](LICENSE)；其他授權資訊見[第三方聲明](THIRD_PARTY_NOTICES.md)。

[端點覆蓋、限制與驗證紀錄](docs/endpoint-audit.zh_tw.md)。
