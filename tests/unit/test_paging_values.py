"""Bad paging values, zero order sizes and reversed times fail locally, sync and async."""

from __future__ import annotations

from typing import Any

import pytest

from dcex import _native

NOWHERE = "http://127.0.0.1:9"
ADDRESS = "0x4444444444444444444444444444444444444444"
OPTIONS: dict[str, dict[str, Any]] = {
    "Arcus": {"base_url": NOWHERE},
    "Backpack": {"base_url": NOWHERE},
    "Binance": {"api_key": "k", "api_secret": "s", "spot_base_url": NOWHERE},
    "Bingx": {"api_key": "k", "api_secret": "s", "base_url": NOWHERE},
    "Bitget": {"api_key": "k", "api_secret": "s", "passphrase": "p", "base_url": NOWHERE},
    "Bybit": {"api_key": "k", "api_secret": "s", "base_url": NOWHERE},
    "Kraken": {"spot_base_url": NOWHERE, "futures_base_url": NOWHERE},
    "Lighter": {"base_url": NOWHERE, "explorer_base_url": NOWHERE},
    "Okx": {"api_key": "k", "api_secret": "s", "passphrase": "p", "base_url": NOWHERE},
    "Ondo": {"base_url": NOWHERE},
}
ARCUS = {"address": ADDRESS, "accountIndex": "0"}
KLINE = {"product_symbol": "BTC-USD-SWAP", "timeframe": "1m", "tick_type": "trade"}
OTC_DATES = {"start_date": "1767225600", "end_date": "1767312000"}
SPOT = {"product_symbol": "BTC-USDT-SPOT", "side": "buy", "price": "1"}
SWAP = {"product_symbol": "BTC-USDT-SWAP", "side": "buy"}
FUTURES = {"product_symbol": "BTC-USD-SWAP", "side": "buy", "orderType": "mkt"}
ONDO_ORDER = {"market": "AAPL-USD.P", "side": "buy", "price": "1"}
NOW = "1700000000000"
LATER = "1700000000001"
SWAP_KLINE = {"product_symbol": "BTC-USDT-SWAP", "interval": "1m"}
BINANCE_END = {"endTimestamp": NOW}
BYBIT_END = {"endDate": "2024-01-31"}
CUSTODY_END = {"created_at_to": "2024-01-31"}
PARTNER = {
    "startTime": "1699183026000",
    "endTime": "1699269426000",
    "pageIndex": "1",
    "pageSize": "100",
}
TRANSFER = {
    "coin": "USDT",
    "userAccountType": "1",
    "userAccount": "1",
    "amount": "1",
    "walletType": "1",
}
CLOSE = {**SWAP, "orderType": "Market", "reduceOnly": "true", "closeOnTrigger": "true"}

REJECTED: list[tuple[str, str, str, dict[str, str], str, str]] = [
    ("Arcus", "public", "get_fills", ARCUS, "limit", "0"),
    ("Arcus", "public", "get_open_orders", ARCUS, "limit", "1001"),
    ("Binance", "private", "hashrate_resale_list", {}, "pageIndex", "0"),
    ("Binance", "private", "get_dual_investment_positions", {}, "pageSize", "0"),
    ("Binance", "private", "get_c2c_trade_history", {}, "rows", "-1"),
    ("Binance", "private", "prediction_query_positions", {"walletAddress": "w"}, "offset", "-1"),
    ("Binance", "public", "prediction_market_search", {"query": "a"}, "topK", "51"),
    ("Bingx", "public", "get_content_v1_announcement", {"contentType": "1"}, "page", "0"),
    ("Bitget", "private", "broker_get_trade_volume", {}, "pageNo", "0"),
    ("Bitget", "private", "affiliate_get_customer_list", {}, "pageNo", "abc"),
    ("Bitget", "private", "stock_plus_assets_get_cash_flow", {}, "size", "10001"),
    ("Bybit", "private", "get_alpha_prediction_position_list", {}, "pageIndex", "0"),
    ("Bybit", "private", "get_compliance_appeal_list", {}, "pageSize", "101"),
    ("Bybit", "private", "get_p2p_my_ads", {}, "page", "abc"),
    ("Kraken", "public", "get_futures_kline", KLINE, "count", "-1"),
    ("Kraken", "private", "get_custody_vaults", {}, "limit", "0"),
    ("Kraken", "private", "get_earn_strategies", {}, "limit", "0"),
    ("Lighter", "public", "get_explorer_market_logs", {"symbol": "ETH"}, "offset", "-1"),
    ("Lighter", "private", "list_rfqs", {}, "limit", "0"),
    ("Okx", "public", "get_announcements", {}, "page", "0"),
    ("Ondo", "public", "get_trades", {"market": "AAPL-USD.P"}, "limit", "0"),
    ("Ondo", "private", "get_fills", {}, "limit", "1001"),
    # Order sizes of 0
    ("Backpack", "private", "place_limit_order", SPOT, "quantity", "0"),
    ("Binance", "private", "place_limit_buy_order", SPOT, "quantity", "0"),
    ("Bitget", "private", "cfd_trade_close_positions", {"positionId": "1"}, "qty", "0"),
    ("Bybit", "private", "place_market_order", SWAP, "qty", "0"),
    ("Bybit", "private", "sell_alpha_prediction", {}, "size", "0.0"),
    ("Kraken", "private", "place_futures_market_order", FUTURES, "size", "0"),
    ("Kraken", "private", "amend_spot_order", {"txid": "t"}, "order_qty", "0"),
    ("Okx", "private", "place_market_order", SWAP, "sz", "0"),
    ("Okx", "public", "get_orderbook", {"product_symbol": "BTC-USDT-SPOT"}, "sz", "0"),
    ("Ondo", "private", "place_order", ONDO_ORDER, "size", "0"),
    ("Ondo", "private", "place_spot_order", ONDO_ORDER, "size", "0.0"),
    # A start after its end
    ("Arcus", "public", "get_fills", {**ARCUS, "to": NOW}, "from", LATER),
    ("Binance", "private", "get_c2c_trade_history", BINANCE_END, "startTimestamp", LATER),
    ("Bitget", "private", "stock_plus_orders_get_history_orders", {"endAt": NOW}, "startAt", LATER),
    ("Bybit", "public", "get_kline", {**SWAP_KLINE, "end": NOW}, "start", LATER),
    ("Bybit", "private", "get_affiliate_aff_user_list", BYBIT_END, "startDate", "2024-02-01"),
    ("Kraken", "private", "get_custody_vaults", CUSTODY_END, "created_at_from", "2024-02-01"),
    ("Ondo", "private", "export_deposits_csv", {"end_time": NOW}, "start_time", LATER),
    # recvWindow of 0 or less
    ("Bingx", "private", "get_agent_v1_asset_partner_data", PARTNER, "recvWindow", "0"),
    ("Bingx", "private", "transfer_sub_account_internal", TRANSFER, "recvWindow", "0"),
]
# Documented values, so only the missing server or credentials stop the request.
ACCEPTED: list[tuple[str, str, str, dict[str, str], str, str]] = [
    ("Bybit", "private", "get_referral_user_invitations", {}, "page", "0"),
    ("Kraken", "public", "get_futures_kline", KLINE, "count", "0"),
    ("Kraken", "private", "get_otc_spot_trade_history", OTC_DATES, "limit", "0"),
    ("Okx", "private", "get_affiliate_invitee_list", {}, "page", "0"),
    ("Bybit", "private", "place_order", CLOSE, "qty", "0"),
    ("Bybit", "public", "get_kline", {**SWAP_KLINE, "end": NOW}, "start", NOW),
    # Account codes, not times: funding (6) to trading (18) and back.
    ("Okx", "private", "funds_transfer", {"ccy": "USDT", "amt": "1", "to": "6"}, "from", "18"),
]


async def _error(
    exchange: str,
    visibility: str,
    method: str,
    params: dict[str, str],
    asynchronous: bool,
) -> Exception:
    client = getattr(_native, f"{exchange}HttpClient")(timeout=1, **OPTIONS[exchange])
    call = getattr(client, f"{visibility}_request_json" + ("_async" if asynchronous else ""))
    with pytest.raises(Exception) as caught:
        result = call(method, list(params.items()))
        if asynchronous:
            await result
    return caught.value


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("exchange,visibility,method,params,key,value", REJECTED)
async def test_undocumented_values_are_not_sent(
    exchange: str,
    visibility: str,
    method: str,
    params: dict[str, str],
    key: str,
    value: str,
    asynchronous: bool,
) -> None:
    """Reject the value with an error naming the parameter."""
    error = await _error(exchange, visibility, method, {**params, key: value}, asynchronous)
    assert isinstance(error, ValueError), repr(error)
    assert key in str(error)


@pytest.mark.asyncio
@pytest.mark.parametrize("asynchronous", [False, True])
@pytest.mark.parametrize("exchange,visibility,method,params,key,value", ACCEPTED)
async def test_documented_values_pass_the_local_checks(
    exchange: str,
    visibility: str,
    method: str,
    params: dict[str, str],
    key: str,
    value: str,
    asynchronous: bool,
) -> None:
    """Let a documented value through to the transport or credential check."""
    error = await _error(exchange, visibility, method, {**params, key: value}, asynchronous)
    assert not (isinstance(error, ValueError) and key in str(error)), repr(error)
