//! Route coverage for every Kraken dispatch name against the official REST docs
//! (https://docs.kraken.com/api-reference/), exercised through a local server.

use std::collections::{BTreeSet, HashMap};
use std::time::Duration;

use super::helpers::{KrakenClient, SECRET, spot_signature};

/// Rows: (public, method name, params, HTTP method, path).
#[allow(clippy::type_complexity)]
const ROUTE_CASES: &[(bool, &str, &[(&str, &str)], &str, &str)] = &[
    (
        true,
        "get_futures_liquidity_pool_statistics",
        &[("since", "1"), ("interval", "60")],
        "GET",
        "/api/charts/v1/analytics/liquidity-pool",
    ),
    (
        true,
        "get_futures_market_price",
        &[("tradeable", "PF_XBTUSD")],
        "GET",
        "/api/history/v3/market/PF_XBTUSD/price",
    ),
    (
        true,
        "get_futures_market_orders",
        &[("tradeable", "PF_XBTUSD")],
        "GET",
        "/api/history/v3/market/PF_XBTUSD/orders",
    ),
    (
        true,
        "get_futures_market_executions",
        &[("tradeable", "PF_XBTUSD")],
        "GET",
        "/api/history/v3/market/PF_XBTUSD/executions",
    ),
    (
        true,
        "get_futures_chart_resolutions",
        &[("tick_type", "trade"), ("symbol", "PF_XBTUSD")],
        "GET",
        "/api/charts/v1/trade/PF_XBTUSD",
    ),
    (
        true,
        "get_futures_chart_markets",
        &[("tick_type", "trade")],
        "GET",
        "/api/charts/v1/trade",
    ),
    (
        true,
        "get_futures_chart_types",
        &[],
        "GET",
        "/api/charts/v1/",
    ),
    (
        false,
        "edit_spot_order",
        &[
            ("pair", "XBTUSD"),
            ("txid", "OID"),
            ("price", "+5%"),
            ("userref", "-1"),
            ("validate", "true"),
        ],
        "POST",
        "/0/private/EditOrder",
    ),
    (
        false,
        "get_withdrawal_addresses",
        &[],
        "POST",
        "/0/private/WithdrawAddresses",
    ),
    (
        false,
        "get_withdrawal_information",
        &[("asset", "XBT"), ("key", "destination"), ("amount", "1")],
        "POST",
        "/0/private/WithdrawInfo",
    ),
    (
        false,
        "get_withdrawal_methods",
        &[],
        "POST",
        "/0/private/WithdrawMethods",
    ),
    (
        false,
        "get_withdrawal_status",
        &[],
        "POST",
        "/0/private/WithdrawStatus",
    ),
    (
        false,
        "delete_spot_export_report",
        &[("id", "report1"), ("type", "cancel")],
        "POST",
        "/0/private/RemoveExport",
    ),
    (
        false,
        "get_spot_export_status",
        &[("report", "trades")],
        "POST",
        "/0/private/ExportStatus",
    ),
    (
        false,
        "request_spot_export_report",
        &[
            ("report", "trades"),
            ("format", "CSV"),
            ("description", "history"),
            ("starttm", "1700000000"),
            ("endtm", "1700000060"),
        ],
        "POST",
        "/0/private/AddExport",
    ),
    (
        false,
        "simulate_futures_portfolio",
        &[(
            "json",
            "{\"positions\":[{\"instrument\":\"PF_XBTUSD\",\"size\":-1.25,\"entryPrice\":60000.25}]}",
        )],
        "POST",
        "/derivatives/api/v3/portfolio-margining/simulate",
    ),
    (
        false,
        "simulate_futures_option_iv",
        &[(
            "json",
            "{\"options\":[{\"instrument\":\"OK_XBTUSD_251226_C_100000\",\"price\":1250.5}]}",
        )],
        "POST",
        "/derivatives/api/v3/portfolio-margining/simulate-iv",
    ),
    (
        true,
        "get_futures_market_analytics",
        &[
            ("symbol", "PF_XBTUSD"),
            ("analytics_type", "open-interest"),
            ("since", "1700000000"),
            ("interval", "60"),
        ],
        "GET",
        "/api/charts/v1/analytics/PF_XBTUSD/open-interest",
    ),
    (
        false,
        "check_futures_api_key",
        &[],
        "GET",
        "/api/auth/v1/api-keys/v3/check",
    ),
    (
        true,
        "get_futures_ticker",
        &[("symbol", "PF_XBTUSD")],
        "GET",
        "/derivatives/api/v3/tickers/PF_XBTUSD",
    ),
    (
        false,
        "get_futures_pnl_preferences",
        &[],
        "GET",
        "/derivatives/api/v3/pnlpreferences",
    ),
    (
        false,
        "set_futures_pnl_preference",
        &[("symbol", "PF_XBTUSD"), ("pnlPreference", "USD")],
        "PUT",
        "/derivatives/api/v3/pnlpreferences",
    ),
    (
        false,
        "delete_futures_pnl_preference",
        &[("symbol", "PF_XBTUSD")],
        "DELETE",
        "/derivatives/api/v3/pnlpreferences",
    ),
    (
        false,
        "get_futures_options_mm_greek_limits",
        &[],
        "GET",
        "/derivatives/api/v3/options-mm-greek-limits",
    ),
    (
        false,
        "set_futures_options_mm_greek_limits",
        &[("currency", "BTC"), ("deltaLimit", "10")],
        "PUT",
        "/derivatives/api/v3/options-mm-greek-limits",
    ),
    (
        false,
        "delete_futures_options_mm_greek_limits",
        &[("currency", "BTC")],
        "DELETE",
        "/derivatives/api/v3/options-mm-greek-limits",
    ),
    (
        false,
        "get_futures_transfers",
        &[("lastTransferTime", "2026-01-01T00:00:00.000Z")],
        "GET",
        "/derivatives/api/v3/transfers",
    ),
    (
        false,
        "create_spot_subaccount",
        &[("username", "trader1"), ("email", "trader@example.com")],
        "POST",
        "/0/private/CreateSubaccount",
    ),
    (
        false,
        "get_futures_subaccounts",
        &[],
        "GET",
        "/derivatives/api/v3/subaccounts",
    ),
    (
        true,
        "get_spot_post_trade_data",
        &[("symbol", "BTC/USD")],
        "GET",
        "/0/public/PostTrade",
    ),
    (
        true,
        "get_spot_pre_trade_data",
        &[("symbol", "BTC/USD")],
        "GET",
        "/0/public/PreTrade",
    ),
    (
        false,
        "get_spot_api_key_info",
        &[],
        "POST",
        "/0/private/GetApiKeyInfo",
    ),
    (
        false,
        "get_spot_credit_lines",
        &[("rebase_multiplier", "base")],
        "POST",
        "/0/private/CreditLines",
    ),
    (
        false,
        "get_spot_order_amends",
        &[("order_id", "OID-1"), ("rebase_multiplier", "base")],
        "POST",
        "/0/private/OrderAmends",
    ),
    (
        false,
        "get_spot_wallet_accounts",
        &[],
        "POST",
        "/0/private/ListWalletAccounts",
    ),
    (
        false,
        "get_spot_ledger_entries",
        &[
            ("id", "ledger1,ledger2"),
            ("trades", "true"),
            ("rebase_multiplier", "base"),
        ],
        "POST",
        "/0/private/QueryLedgers",
    ),
    (
        false,
        "get_futures_portfolio_margin_parameters",
        &[],
        "GET",
        "/derivatives/api/v3/portfolio-margining/parameters",
    ),
    (
        false,
        "get_futures_unwind_queue",
        &[],
        "GET",
        "/derivatives/api/v3/unwindqueue",
    ),
    (
        false,
        "get_futures_notifications",
        &[],
        "GET",
        "/derivatives/api/v3/notifications",
    ),
    (
        true,
        "get_spot_grouped_orderbook",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("depth", "25"),
            ("grouping", "100"),
        ],
        "GET",
        "/0/public/GroupedBook",
    ),
    (
        true,
        "get_spot_maintenance_schedule",
        &[],
        "GET",
        "/0/public/MaintenanceSchedule",
    ),
    (
        false,
        "get_futures_self_trade_strategy",
        &[],
        "GET",
        "/derivatives/api/v3/self-trade-strategy",
    ),
    (
        false,
        "set_futures_self_trade_strategy",
        &[("strategy", "CANCEL_MAKER_SELF")],
        "PUT",
        "/derivatives/api/v3/self-trade-strategy",
    ),
    (
        false,
        "get_futures_trading_instruments",
        &[("contractType", "[\"futures_inverse\",\"flexible_futures\"]")],
        "GET",
        "/derivatives/api/v3/trading/instruments",
    ),
    (
        false,
        "get_futures_subaccount_trading_status",
        &[("subaccountUid", "abcd-1234")],
        "GET",
        "/derivatives/api/v3/subaccount/abcd-1234/trading-enabled",
    ),
    (
        false,
        "set_futures_subaccount_trading_status",
        &[("subaccountUid", "abcd-1234"), ("tradingEnabled", "false")],
        "PUT",
        "/derivatives/api/v3/subaccount/abcd-1234/trading-enabled",
    ),
    (
        false,
        "get_spot_trades_info",
        &[
            ("txid", "trade-1,trade-2"),
            ("trades", "true"),
            ("rebase_multiplier", "base"),
        ],
        "POST",
        "/0/private/QueryTrades",
    ),
    (
        false,
        "get_futures_account_log_csv",
        &[("conversion_details", "true")],
        "GET",
        "/api/history/v3/accountlogcsv",
    ),
    (
        false,
        "get_futures_account_log",
        &[
            ("since", "1000"),
            ("before", "2000"),
            ("count", "10"),
            ("conversion_details", "true"),
            ("info", "[\"futures trade\",\"funding rate change\"]"),
        ],
        "GET",
        "/api/history/v3/account-log",
    ),
    (
        false,
        "get_futures_execution_events",
        &[("since", "1000"), ("before", "2000"), ("count", "10")],
        "GET",
        "/api/history/v3/executions",
    ),
    (
        false,
        "get_futures_order_events",
        &[("since", "1000"), ("before", "2000"), ("count", "10")],
        "GET",
        "/api/history/v3/orders",
    ),
    (
        false,
        "get_futures_position_events",
        &[("since", "1000"), ("before", "2000"), ("count", "10")],
        "GET",
        "/api/history/v3/positions",
    ),
    (
        false,
        "get_futures_trigger_events",
        &[("since", "1000"), ("before", "2000"), ("count", "10")],
        "GET",
        "/api/history/v3/triggers",
    ),
    (
        false,
        "get_futures_rest_transactions",
        &[("since", "1000"), ("sort", "asc"), ("count", "10")],
        "GET",
        "/api/history/v3/resttransactions",
    ),
    (
        false,
        "get_spot_deposit_addresses",
        &[("asset", "XBT"), ("method", "Bitcoin")],
        "POST",
        "/0/private/DepositAddresses",
    ),
    (
        false,
        "get_spot_deposit_methods",
        &[("asset", "XBT")],
        "POST",
        "/0/private/DepositMethods",
    ),
    (
        true,
        "get_futures_instrument_status",
        &[("product_symbol", "BTC-USD-SWAP")],
        "GET",
        "/derivatives/api/v3/instruments/PF_XBTUSD/status",
    ),
    (
        true,
        "get_futures_instrument_statuses",
        &[("contractType", "[\"futures_inverse\",\"flexible_futures\"]")],
        "GET",
        "/derivatives/api/v3/instruments/status",
    ),
    (
        false,
        "transfer_spot_sub_account",
        &[
            ("asset", "XBT"),
            ("amount", "1.25"),
            ("from", "master-id"),
            ("to", "sub-id"),
        ],
        "POST",
        "/0/private/AccountTransfer",
    ),
    (
        false,
        "transfer_futures_sub_account",
        &[
            ("fromUser", "master-id"),
            ("toUser", "sub-id"),
            ("fromAccount", "cash"),
            ("toAccount", "flex"),
            ("unit", "USD"),
            ("amount", "1.25"),
        ],
        "POST",
        "/derivatives/api/v3/transfer/subaccount",
    ),
    (
        false,
        "get_spot_deposit_status",
        &[("cursor", "true"), ("limit", "10")],
        "POST",
        "/0/private/DepositStatus",
    ),
    (
        false,
        "get_spot_level3_orderbook",
        &[("product_symbol", "BTC-USD-SPOT"), ("depth", "0")],
        "POST",
        "/0/private/Level3",
    ),
    (
        false,
        "manage_futures_batch_orders",
        &[(
            "orders",
            r#"[{"order":"send","order_tag":"1","orderType":"lmt","product_symbol":"BTC-USD-SWAP","side":"buy","size":1,"limitPrice":100},{"order":"cancel","cliOrdId":"c-2"}]"#,
        )],
        "POST",
        "/derivatives/api/v3/batchorder",
    ),
    (
        true,
        "get_futures_funding_history",
        &[("product_symbol", "BTC-USD-SWAP")],
        "GET",
        "/derivatives/api/v3/historical-funding-rates",
    ),
    (
        false,
        "place_spot_batch_orders",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            (
                "orders",
                "[{\"type\":\"buy\",\"ordertype\":\"limit\",\"price\":\"100\",\"volume\":\"1\"},{\"type\":\"sell\",\"ordertype\":\"market\",\"volume\":\"1\"}]",
            ),
            ("validate", "true"),
        ],
        "POST",
        "/0/private/AddOrderBatch",
    ),
    (
        false,
        "cancel_spot_batch_orders",
        &[
            ("orders", "[\"OABC\",42]"),
            ("cl_ord_ids", "[\"client-a\"]"),
        ],
        "POST",
        "/0/private/CancelOrderBatch",
    ),
    (
        false,
        "get_spot_extended_balance",
        &[("rebase_multiplier", "base")],
        "POST",
        "/0/private/BalanceEx",
    ),
    (
        false,
        "get_futures_leverage_preferences",
        &[],
        "GET",
        "/derivatives/api/v3/leveragepreferences",
    ),
    (
        false,
        "set_futures_leverage_preference",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("margin_mode", "isolated"),
            ("maxLeverage", "3"),
        ],
        "PUT",
        "/derivatives/api/v3/leveragepreferences",
    ),
    (true, "get_server_time", &[], "GET", "/0/public/Time"),
    (
        true,
        "get_instrument_definitions",
        &[("limit", "500")],
        "PUT",
        "/0/public/InstrumentDefinitions",
    ),
    (
        true,
        "get_spot_system_status",
        &[],
        "GET",
        "/0/public/SystemStatus",
    ),
    (true, "get_spot_assets", &[], "GET", "/0/public/Assets"),
    (
        true,
        "get_spot_asset_pairs",
        &[("info", "info")],
        "GET",
        "/0/public/AssetPairs",
    ),
    (
        true,
        "get_spot_ticker",
        &[("product_symbol", "BTC-USD-SPOT")],
        "GET",
        "/0/public/Ticker",
    ),
    (
        true,
        "get_spot_orderbook",
        &[("product_symbol", "BTC-USD-SPOT")],
        "GET",
        "/0/public/Depth",
    ),
    (
        true,
        "get_spot_public_trades",
        &[("product_symbol", "BTC-USD-SPOT")],
        "GET",
        "/0/public/Trades",
    ),
    (
        true,
        "get_spot_kline",
        &[("product_symbol", "BTC-USD-SPOT"), ("interval", "1")],
        "GET",
        "/0/public/OHLC",
    ),
    (
        true,
        "get_spot_spread",
        &[("product_symbol", "BTC-USD-SPOT")],
        "GET",
        "/0/public/Spread",
    ),
    (
        true,
        "get_futures_instruments",
        &[],
        "GET",
        "/derivatives/api/v3/instruments",
    ),
    (
        true,
        "get_futures_tickers",
        &[],
        "GET",
        "/derivatives/api/v3/tickers",
    ),
    (
        true,
        "get_futures_orderbook",
        &[("product_symbol", "BTC-USD-SWAP")],
        "GET",
        "/derivatives/api/v3/orderbook",
    ),
    (
        true,
        "get_futures_public_trades",
        &[("product_symbol", "BTC-USD-SWAP")],
        "GET",
        "/derivatives/api/v3/history",
    ),
    (
        true,
        "get_futures_kline",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("timeframe", "1m"),
            ("tick_type", "trade"),
        ],
        "GET",
        "/api/charts/v1/trade/PF_XBTUSD/1m",
    ),
    (
        false,
        "get_spot_account_balance",
        &[],
        "POST",
        "/0/private/Balance",
    ),
    (
        false,
        "get_spot_trade_balance",
        &[],
        "POST",
        "/0/private/TradeBalance",
    ),
    (
        false,
        "get_spot_open_positions",
        &[],
        "POST",
        "/0/private/OpenPositions",
    ),
    (false, "get_spot_ledgers", &[], "POST", "/0/private/Ledgers"),
    (
        false,
        "get_spot_trade_volume",
        &[],
        "POST",
        "/0/private/TradeVolume",
    ),
    (
        false,
        "wallet_transfer_to_futures",
        &[
            ("asset", "USD"),
            ("amount", "1"),
            ("from", "Spot Wallet"),
            ("to", "Futures Wallet"),
        ],
        "POST",
        "/0/private/WalletTransfer",
    ),
    (
        false,
        "get_earn_strategies",
        &[],
        "POST",
        "/0/private/Earn/Strategies",
    ),
    (
        false,
        "get_earn_allocations",
        &[],
        "POST",
        "/0/private/Earn/Allocations",
    ),
    (
        false,
        "allocate_earn_funds",
        &[("strategy_id", "strategy"), ("amount", "1")],
        "POST",
        "/0/private/Earn/Allocate",
    ),
    (
        false,
        "deallocate_earn_funds",
        &[("strategy_id", "strategy"), ("amount", "1")],
        "POST",
        "/0/private/Earn/Deallocate",
    ),
    (
        false,
        "get_earn_allocation_status",
        &[("strategy_id", "strategy")],
        "POST",
        "/0/private/Earn/AllocateStatus",
    ),
    (
        false,
        "get_earn_deallocation_status",
        &[("strategy_id", "strategy")],
        "POST",
        "/0/private/Earn/DeallocateStatus",
    ),
    (
        false,
        "place_spot_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("type", "buy"),
            ("ordertype", "limit"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_market_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("type", "buy"),
            ("volume", "0.01"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_market_buy_order",
        &[("product_symbol", "BTC-USD-SPOT"), ("volume", "0.01")],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_market_sell_order",
        &[("product_symbol", "BTC-USD-SPOT"), ("volume", "0.01")],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_limit_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("type", "buy"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_limit_buy_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_limit_sell_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_post_only_limit_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("type", "sell"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_post_only_limit_buy_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "place_spot_post_only_limit_sell_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("volume", "0.01"),
            ("price", "100"),
        ],
        "POST",
        "/0/private/AddOrder",
    ),
    (
        false,
        "get_spot_open_orders",
        &[],
        "POST",
        "/0/private/OpenOrders",
    ),
    (
        false,
        "get_spot_closed_orders",
        &[],
        "POST",
        "/0/private/ClosedOrders",
    ),
    (
        false,
        "get_spot_orders",
        &[("txid", "OABC-123")],
        "POST",
        "/0/private/QueryOrders",
    ),
    (
        false,
        "get_spot_trade_history",
        &[],
        "POST",
        "/0/private/TradesHistory",
    ),
    (
        false,
        "amend_spot_order",
        &[("txid", "OABC-123"), ("order_qty", "1.25")],
        "POST",
        "/0/private/AmendOrder",
    ),
    (
        false,
        "cancel_spot_order",
        &[("txid", "OABC-123")],
        "POST",
        "/0/private/CancelOrder",
    ),
    (
        false,
        "cancel_spot_all_orders",
        &[],
        "POST",
        "/0/private/CancelAll",
    ),
    (
        false,
        "cancel_spot_all_orders_after",
        &[("timeout", "60")],
        "POST",
        "/0/private/CancelAllOrdersAfter",
    ),
    (
        false,
        "get_spot_websocket_token",
        &[],
        "POST",
        "/0/private/GetWebSocketsToken",
    ),
    (
        false,
        "get_futures_accounts",
        &[],
        "GET",
        "/derivatives/api/v3/accounts",
    ),
    (
        false,
        "get_futures_open_positions",
        &[],
        "GET",
        "/derivatives/api/v3/openpositions",
    ),
    (
        false,
        "get_futures_fills",
        &[],
        "GET",
        "/derivatives/api/v3/fills",
    ),
    (
        false,
        "futures_wallet_transfer",
        &[
            ("amount", "1"),
            ("fromAccount", "cash"),
            ("toAccount", "flex"),
            ("unit", "USD"),
        ],
        "POST",
        "/derivatives/api/v3/transfer",
    ),
    (
        false,
        "withdraw_futures_to_spot_wallet",
        &[("amount", "1"), ("currency", "USD")],
        "POST",
        "/derivatives/api/v3/withdrawal",
    ),
    (
        false,
        "place_futures_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "buy"),
            ("orderType", "lmt"),
            ("size", "1"),
            ("limitPrice", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_market_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "buy"),
            ("size", "1"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_market_buy_order",
        &[("product_symbol", "BTC-USD-SWAP"), ("size", "1")],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_market_sell_order",
        &[("product_symbol", "BTC-USD-SWAP"), ("size", "1")],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_limit_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "buy"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_limit_buy_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_limit_sell_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_post_only_limit_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("side", "sell"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_post_only_limit_buy_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "place_futures_post_only_limit_sell_order",
        &[
            ("product_symbol", "BTC-USD-SWAP"),
            ("size", "1"),
            ("price", "100"),
        ],
        "POST",
        "/derivatives/api/v3/sendorder",
    ),
    (
        false,
        "get_futures_open_orders",
        &[],
        "GET",
        "/derivatives/api/v3/openorders",
    ),
    (
        false,
        "get_futures_order_status",
        &[("orderIds", "order-1")],
        "POST",
        "/derivatives/api/v3/orders/status",
    ),
    (
        false,
        "edit_futures_order",
        &[("orderId", "order-1"), ("limitPrice", "101")],
        "POST",
        "/derivatives/api/v3/editorder",
    ),
    (
        false,
        "cancel_futures_order",
        &[("order_id", "order-1")],
        "POST",
        "/derivatives/api/v3/cancelorder",
    ),
    (
        false,
        "cancel_futures_all_orders",
        &[],
        "POST",
        "/derivatives/api/v3/cancelallorders",
    ),
    (
        false,
        "cancel_futures_all_orders_after",
        &[("timeout", "60")],
        "POST",
        "/derivatives/api/v3/cancelallordersafter",
    ),
    // The Futures OpenAPI marks timeout optional.
    (
        false,
        "cancel_futures_all_orders_after",
        &[],
        "POST",
        "/derivatives/api/v3/cancelallordersafter",
    ),
];

fn serve_one(
    spot_body: &'static str,
    futures_body: &'static str,
) -> (String, std::thread::JoinHandle<(String, String)>) {
    use std::io::{Read, Write};
    use std::net::TcpListener;

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}", listener.local_addr().expect("address"));
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("accept");
        let mut data = Vec::new();
        let mut buffer = [0u8; 4096];
        loop {
            let size = stream.read(&mut buffer).expect("read");
            if size == 0 {
                break;
            }
            data.extend_from_slice(&buffer[..size]);
            let text = String::from_utf8_lossy(&data);
            if let Some(end) = text.find("\r\n\r\n") {
                let length = text[..end]
                    .lines()
                    .find_map(|line| {
                        let (name, value) = line.split_once(':')?;
                        if name.eq_ignore_ascii_case("content-length") {
                            value.trim().parse::<usize>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0);
                if data.len() >= end + 4 + length {
                    break;
                }
            }
        }
        let text = String::from_utf8_lossy(&data).into_owned();
        let (head, body) = text.split_once("\r\n\r\n").unwrap_or((text.as_str(), ""));
        let response = if head.lines().next().unwrap_or_default().contains(" /0/") {
            spot_body
        } else {
            futures_body
        };
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            response.len(),
            response
        )
        .expect("write");
        (head.to_string(), body.to_string())
    });
    (url, handle)
}

fn client_for(url: String) -> KrakenClient {
    KrakenClient::with_base_urls(
        Some("spot-key".into()),
        Some(SECRET.into()),
        Some("futures-key".into()),
        Some(SECRET.into()),
        Duration::from_secs(10),
        url.clone(),
        url,
    )
    .expect("client")
}

fn pairs(params: &[(&str, &str)]) -> Vec<(String, String)> {
    params
        .iter()
        .map(|(key, value)| (key.to_string(), value.to_string()))
        .collect()
}

#[test]
fn asset_listings_take_include_spv() {
    // Change log 2026-11-26: include_spv=false leaves out tokenized SPV entries.
    for name in ["get_spot_assets", "get_spot_asset_pairs"] {
        let (url, handle) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
        let client = client_for(url);
        crate::http::block_on(async move {
            client
                .public_request(name, pairs(&[("include_spv", "false")]))
                .await
        })
        .expect(name);
        let (head, _) = handle.join().expect("server");
        let line = head.lines().next().unwrap_or_default();
        assert!(line.contains("include_spv=false"), "{name}: {line}");
        let client = client_for("http://127.0.0.1:9".to_string());
        let error = crate::http::block_on(async move {
            client
                .public_request(name, pairs(&[("include_spv", "no")]))
                .await
        })
        .expect_err("invalid include_spv");
        assert!(error.to_string().contains("include_spv"), "{name}: {error}");
    }
}

#[test]
fn option_iv_simulation_sends_the_documented_body() {
    // futures-rest.yaml simulateIv: json = SimulateIvRequest {options: <= 500 x
    // {instrument, price}}, sent as postData like simulate; production answers
    // authenticationError there, like other routes.
    let (url, handle) = serve_one("{}", r#"{"result":"success","options":[]}"#);
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .private_request(
                "simulate_futures_option_iv",
                pairs(&[(
                    "json",
                    r#"{"options":[{"instrument":"OK_XBTUSD_251226_C_100000","price":"1250.50"}]}"#,
                )]),
            )
            .await
    })
    .expect("option list");
    let (head, body) = handle.join().expect("server");
    assert!(
        head.starts_with("POST /derivatives/api/v3/portfolio-margining/simulate-iv HTTP/1.1"),
        "{head}"
    );
    let sent: Vec<(String, String)> = url::form_urlencoded::parse(body.as_bytes())
        .into_owned()
        .collect();
    assert_eq!(
        sent,
        vec![(
            "json".to_string(),
            r#"{"options":[{"instrument":"OK_XBTUSD_251226_C_100000","price":1250.50}]}"#
                .to_string()
        )],
        "{body}"
    );

    let too_many = format!(
        r#"{{"options":[{}]}}"#,
        [r#"{"instrument":"OK_A","price":1}"#; 501].join(",")
    );
    for (body, message) in [
        (
            too_many.as_str(),
            "options: array length is outside the documented range",
        ),
        (
            r#"{"options":[{"instrument":"OK_A","price":-1}]}"#,
            "price requires a plain decimal string",
        ),
        (
            r#"{"options":[{"instrument":"OK_A"}]}"#,
            "price: required nested field is missing",
        ),
        (
            r#"{"options":[{"instrument":"OK_A","price":1,"size":1}]}"#,
            "size: unknown nested field",
        ),
        (
            r#"{"options":[{"instrument":"","price":1}]}"#,
            "instrument: has an invalid string length",
        ),
        (
            r#"{"positions":[]}"#,
            "options: required nested field is missing",
        ),
        ("not json", "json must be a JSON object"),
    ] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let params = pairs(&[("json", body)]);
        let error = crate::http::block_on(async move {
            client
                .private_request("simulate_futures_option_iv", params)
                .await
        })
        .expect_err(message);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{message}: {error}"
        );
        assert!(error.to_string().contains(message), "{message}: {error}");
    }
}

#[test]
fn account_transfers_select_one_account() {
    let send = |params: &'static [(&'static str, &'static str)]| {
        let (url, handle) = serve_one(r#"{"error":[],"result":{"transfers":[]}}"#, "{}");
        let client = client_for(url);
        crate::http::block_on(async move {
            client
                .private_request("get_spot_account_transfers", pairs(params))
                .await
        })
        .expect("transfers");
        handle.join().expect("server")
    };
    let header = |head: &str, name: &str| {
        head.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            key.eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    };
    // account_id is a query parameter, and the signature covers it.
    let (head, body) = send(&[("account_id", "AA12"), ("cursor", "next"), ("limit", "50")]);
    let target = "/0/private/ListAccountTransfers?account_id=AA12";
    assert!(
        head.starts_with(&format!("POST {target} HTTP/1.1")),
        "{head}"
    );
    let sent: serde_json::Value = serde_json::from_str(&body).expect("JSON body");
    assert_eq!(sent["cursor"], "next");
    assert_eq!(sent["limit"], 50);
    assert!(sent.get("account_id").is_none(), "{body}");
    let nonce = sent["nonce"].to_string();
    assert_eq!(
        header(&head, "API-Sign"),
        Some(spot_signature(target, &nonce, &body, SECRET).expect("sign"))
    );
    assert_eq!(header(&head, "x-account-id"), None);
    // An IIBAN goes in the x-account-id header, spaces included.
    let (head, body) = send(&[("x-account-id", "ABCD 1234 EFGH 5678")]);
    assert!(
        head.starts_with("POST /0/private/ListAccountTransfers HTTP/1.1"),
        "{head}"
    );
    assert_eq!(
        header(&head, "x-account-id").as_deref(),
        Some("ABCD 1234 EFGH 5678")
    );
    assert!(!body.contains("ABCD"), "{body}");
    for bad in [
        &[("account_id", "AA12"), ("x-account-id", "ABCD 1234")][..],
        &[("account_id", "all")][..],
        &[("x-account-id", "ABCD 1234,EFGH 5678")][..],
        &[("x-account-id", "ABCD\r\nX: 1")][..],
        &[("limit", "51")][..],
        &[("limit", "0")][..],
    ] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let error = crate::http::block_on(async move {
            client
                .private_request("get_spot_account_transfers", pairs(bad))
                .await
        })
        .expect_err("invalid selection");
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{bad:?}: {error}"
        );
    }
}

/// Sends one private request to a local server; returns its head and JSON body.
fn sent_json(
    name: &'static str,
    params: &'static [(&'static str, &'static str)],
) -> (String, serde_json::Value) {
    let (url, handle) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
    let client = client_for(url);
    crate::http::block_on(async move { client.private_request(name, pairs(params)).await })
        .expect(name);
    let (head, body) = handle.join().expect("server");
    (head, serde_json::from_str(&body).expect("JSON body"))
}

#[track_caller]
fn rejects_offline(name: &'static str, params: &'static [(&'static str, &'static str)]) {
    let client = client_for("http://127.0.0.1:9".to_string());
    let error =
        crate::http::block_on(async move { client.private_request(name, pairs(params)).await })
            .expect_err(name);
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{params:?}: {error}"
    );
}

#[test]
fn ledger_reference_filters_use_a_json_body() {
    let (head, mut body) = sent_json(
        "get_spot_ledgers",
        &[
            ("account_id", "AA12"),
            ("asset", r#"[{"asset":"AAPLx","aclass":"tokenized_asset"}]"#),
            ("type", "trade"),
            ("start", "1700000000"),
            ("end", "L4UESK-KG3EQ-UFO4T5"),
            ("without_count", "true"),
            ("refids", r#"[{"type":"trade","id":"TQE4MS-W66A2-HNRLCE"}]"#),
            ("quote", r#"{"asset":"USD","aclass":"currency"}"#),
        ],
    );
    assert!(
        head.starts_with("POST /0/private/Ledgers?account_id=AA12 HTTP/1.1"),
        "{head}"
    );
    assert!(body["nonce"].is_u64(), "{body}");
    body.as_object_mut().expect("object").remove("nonce");
    assert_eq!(
        body,
        serde_json::json!({
            "asset": [{"asset": "AAPLx", "aclass": "tokenized_asset"}],
            "type": "trade",
            "start": 1_700_000_000,
            "end": "L4UESK-KG3EQ-UFO4T5",
            "without_count": true,
            "refids": [{"type": "trade", "id": "TQE4MS-W66A2-HNRLCE"}],
            "quote": {"asset": "USD", "aclass": "currency"},
        })
    );
    for bad in [
        &[("refids", "T1,T2")][..],
        &[("refids", r#"[{"type":"order","id":"O1"}]"#)][..],
        &[("refids", r#"[{"type":"trade"}]"#)][..],
        &[("quote", r#"{"asset":"AAPLx","aclass":"tokenized_asset"}"#)][..],
        &[("asset", r#"[{"asset":"XBT"}]"#)][..],
    ] {
        rejects_offline("get_spot_ledgers", bad);
    }
}

#[test]
fn group_orders_carry_the_pair_on_every_order() {
    let (head, body) = sent_json(
        "place_spot_group_order",
        &[
            ("product_symbol", "AAPLx-USD-SPOT"),
            ("group_type", "oto"),
            (
                "primary_order",
                r#"{"ordertype":"limit","type":"buy","volume":"1","price":"200"}"#,
            ),
            (
                "orders",
                r#"[{"ordertype":"trailing-stop","type":"sell","volume":"1","price":"+5%"}]"#,
            ),
        ],
    );
    assert!(
        head.starts_with("POST /0/private/AddGroup HTTP/1.1"),
        "{head}"
    );
    assert_eq!(body["group_type"], "oto");
    assert_eq!(
        body["primary_order"],
        serde_json::json!({"ordertype": "limit", "type": "buy", "volume": "1", "price": "200",
            "pair": "AAPLxUSD", "asset_class": "tokenized_asset"})
    );
    assert_eq!(
        body["orders"],
        serde_json::json!([{"ordertype": "trailing-stop", "type": "sell", "volume": "1",
            "price": "+5%", "pair": "AAPLxUSD", "asset_class": "tokenized_asset"}])
    );
    let (head, body) = sent_json("cancel_spot_group_order", &[("group_id", "G1")]);
    assert!(
        head.starts_with("POST /0/private/CancelGroup HTTP/1.1"),
        "{head}"
    );
    assert_eq!(body["group_id"], "G1");
    rejects_offline("cancel_spot_group_order", &[("group_id", " ")]);
    rejects_offline(
        "place_spot_group_order",
        &[
            ("product_symbol", "BTC-USD-SPOT"),
            ("group_type", "oco"),
            ("orders", "[]"),
        ],
    );
}

#[test]
fn account_transfer_signs_the_header_nonce() {
    const FROM: (&str, &str) = ("from", r#"{"account_id":"ABCD 1234 EFGH 5678"}"#);
    const TO: (&str, &str) = ("to", r#"{"account_id":"IJKL 0987 MNOP 6543"}"#);
    const AMOUNT: (&str, &str) = (
        "amount",
        r#"{"asset_amount":{"asset":{"name":"USDC"},"amount":"0.01"}}"#,
    );
    const KEY: &str = "2f1c5a0e-8f0b-4c39-9d5b-0a6f7a1f2b3c";
    let (head, body) = sent_json(
        "create_spot_account_transfer",
        &[FROM, TO, AMOUNT, ("Idempotency-Key", KEY)],
    );
    assert!(
        head.starts_with("POST /transfer/v1/account-transfers HTTP/1.1"),
        "{head}"
    );
    let lower = head.to_ascii_lowercase();
    assert!(lower.contains(&format!("idempotency-key: {KEY}")), "{head}");
    assert!(lower.contains("api-nonce: "), "{head}");
    assert_eq!(
        body,
        serde_json::json!({
            "from": {"account_id": "ABCD 1234 EFGH 5678"},
            "to": {"account_id": "IJKL 0987 MNOP 6543"},
            "amount": {"asset_amount": {"asset": {"name": "USDC"}, "amount": "0.01"}},
        })
    );
    for bad in [
        &[FROM, TO][..],
        &[
            FROM,
            TO,
            (
                "amount",
                r#"{"asset_amount":{"asset":{"name":"USDC"},"amount":"0"}}"#,
            ),
        ][..],
        &[("from", r#"{"wallet":{"type":"default"}}"#), TO, AMOUNT][..],
        &[
            (
                "from",
                r#"{"account_id":"ABCD","wallet":{"type":"margin"}}"#,
            ),
            TO,
            AMOUNT,
        ][..],
        &[FROM, TO, AMOUNT, ("Idempotency-Key", "retry-1")][..],
    ] {
        rejects_offline("create_spot_account_transfer", bad);
    }
}

#[test]
fn pnl_preference_symbol_is_optional() {
    // futures-rest.yaml: PUT and DELETE /pnlpreferences take symbol only for one market;
    // without it they set or remove the account-wide preference.
    for (method, params, expected) in [
        (
            "set_futures_pnl_preference",
            &[("pnlPreference", "USD")][..],
            "PUT /derivatives/api/v3/pnlpreferences?pnlPreference=USD HTTP/1.1",
        ),
        (
            "delete_futures_pnl_preference",
            &[][..],
            "DELETE /derivatives/api/v3/pnlpreferences HTTP/1.1",
        ),
        (
            "delete_futures_pnl_preference",
            &[("symbol", "PF_XBTUSD")][..],
            "DELETE /derivatives/api/v3/pnlpreferences?symbol=PF_XBTUSD HTTP/1.1",
        ),
    ] {
        let (url, handle) = serve_one("{}", r#"{"result":"success"}"#);
        let client = client_for(url);
        let params = pairs(params);
        crate::http::block_on(async move { client.private_request(method, params).await })
            .unwrap_or_else(|error| panic!("{method}: {error}"));
        let (head, _body) = handle.join().expect("server");
        assert!(head.starts_with(expected), "{method}: {head}");
    }
    let client = client_for("http://127.0.0.1:9".to_string());
    let error = crate::http::block_on(async move {
        client
            .private_request(
                "delete_futures_pnl_preference",
                pairs(&[("pnlPreference", "USD")]),
            )
            .await
    })
    .expect_err("DELETE takes symbol only");
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{error}"
    );
}

#[test]
fn cancel_routes_reject_undocumented_parameters() {
    // CancelOrder documents txid and cl_ord_id (userref goes in txid); cancelorder documents
    // order_id, cliOrdId and processBefore. Anything else is a typo, not a filter to drop.
    for (method, params) in [
        (
            "cancel_spot_order",
            &[("txid", "OABC"), ("clientOrderId", "x")][..],
        ),
        (
            "cancel_futures_order",
            &[("order_id", "abc"), ("cliOrdID", "x")][..],
        ),
    ] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let params = pairs(params);
        let error =
            crate::http::block_on(async move { client.private_request(method, params).await })
                .expect_err(method);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{method}: {error}"
        );
    }
}

#[test]
fn every_dispatch_name_uses_official_route() {
    for (public, method, params, http_method, path) in ROUTE_CASES {
        let (url, server) = serve_one(
            r#"{"error":[],"result":{"token":"ws-token"}}"#,
            r#"{"result":"success"}"#,
        );
        let client = client_for(url);
        let params = pairs(params);
        let method_name = method.to_string();
        let public = *public;
        crate::http::block_on(async move {
            if public {
                client.public_request(&method_name, params).await
            } else {
                client.private_request(&method_name, params).await
            }
        })
        .unwrap_or_else(|error| panic!("{method}: {error}"));
        let (head, _body) = server.join().expect("server");
        let request_line = head.lines().next().unwrap_or_default();
        let expected = format!("{http_method} {path}");
        assert!(
            request_line == format!("{expected} HTTP/1.1")
                || request_line.starts_with(&format!("{expected}?")),
            "{method}: {request_line}"
        );
        let lowered = head.to_ascii_lowercase();
        if path.starts_with("/0/private/") {
            assert!(lowered.contains("api-sign:"), "{method} must be signed");
        } else if path.starts_with("/0/public/") {
            assert!(!lowered.contains("api-sign:"), "{method} must be unsigned");
        } else if !public {
            assert!(lowered.contains("authent:"), "{method} must be signed");
        }
    }
}

#[test]
fn route_cases_cover_every_dispatch_name() {
    let source = [
        include_str!("../market.rs"),
        include_str!("../account.rs"),
        include_str!("../earn.rs"),
        include_str!("../trade.rs"),
        include_str!("../trading_controls.rs"),
    ]
    .join("\n");
    let mut names = BTreeSet::new();
    let mut depth = 0_i32;
    for line in source.lines() {
        if depth == 0 {
            if line.contains("match method_name {") || line.contains("match name {") {
                depth = 1;
            }
            continue;
        }
        let trimmed = line.trim_start();
        if depth == 1 && trimmed.starts_with('"') && trimmed.contains("=>") {
            let arm = trimmed.split("=>").next().unwrap_or_default();
            for part in arm.split('|') {
                let name = part.trim().trim_matches('"');
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_') {
                    names.insert(name.to_string());
                }
            }
        }
        depth += line.matches('{').count() as i32 - line.matches('}').count() as i32;
    }
    let covered: BTreeSet<String> = ROUTE_CASES
        .iter()
        .map(|(_, method, ..)| method.to_string())
        .collect();
    assert!(
        names.len() >= 60,
        "parsed only {} dispatch names",
        names.len()
    );
    let missing: Vec<_> = names.difference(&covered).collect();
    assert!(
        missing.is_empty(),
        "dispatch names without route cases: {missing:?}"
    );
}

#[test]
fn spot_add_order_body_matches_documented_fields() {
    let (url, server) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .private_request(
                "place_spot_post_only_limit_sell_order",
                pairs(&[
                    ("product_symbol", "ETH-USD-SPOT"),
                    ("volume", "0.5"),
                    ("price", "2000"),
                    ("cl_ord_id", "client-1"),
                ]),
            )
            .await
    })
    .expect("request");
    let (_head, body) = server.join().expect("server");
    let fields: HashMap<_, _> = body
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .collect();
    assert_eq!(fields.get("pair"), Some(&"ETHUSD"));
    assert_eq!(fields.get("type"), Some(&"sell"));
    assert_eq!(fields.get("ordertype"), Some(&"limit"));
    assert_eq!(fields.get("volume"), Some(&"0.5"));
    assert_eq!(fields.get("price"), Some(&"2000"));
    assert_eq!(fields.get("oflags"), Some(&"post"));
    assert_eq!(fields.get("cl_ord_id"), Some(&"client-1"));
    assert!(fields.contains_key("nonce"));
}

#[test]
fn futures_send_order_body_matches_documented_fields() {
    let (url, server) = serve_one("{}", r#"{"result":"success"}"#);
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .private_request(
                "place_futures_post_only_limit_buy_order",
                pairs(&[
                    ("product_symbol", "ETH-USD-SWAP"),
                    ("size", "3"),
                    ("price", "2000"),
                ]),
            )
            .await
    })
    .expect("request");
    let (head, body) = server.join().expect("server");
    let request_line = head.lines().next().unwrap_or_default();
    let encoded = if body.is_empty() {
        request_line
            .split_whitespace()
            .nth(1)
            .and_then(|target| target.split_once('?'))
            .map(|(_, query)| query.to_string())
            .unwrap_or_default()
    } else {
        body
    };
    let fields: HashMap<_, _> = encoded
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .collect();
    assert_eq!(fields.get("symbol"), Some(&"PF_ETHUSD"));
    assert_eq!(fields.get("side"), Some(&"buy"));
    assert_eq!(fields.get("orderType"), Some(&"post"));
    assert_eq!(fields.get("size"), Some(&"3"));
    assert_eq!(fields.get("limitPrice"), Some(&"2000"));
}

#[test]
fn unknown_dispatch_names_are_rejected_before_transport() {
    let client = KrakenClient::public(Duration::from_secs(10)).expect("client");
    let other = KrakenClient::public(Duration::from_secs(10)).expect("client");
    let public =
        crate::http::block_on(async move { client.public_request("get_nope", Vec::new()).await })
            .expect_err("unknown public");
    assert!(
        public
            .to_string()
            .contains("unsupported Kraken public method")
    );
    let private =
        crate::http::block_on(async move { other.private_request("place_nope", Vec::new()).await })
            .expect_err("unknown private");
    assert!(
        private
            .to_string()
            .contains("unsupported Kraken private method")
    );
}

#[test]
fn history_csv_preserves_text_and_uses_futures_authentication() {
    let csv = "id,info,amount\r\n1,fee,-0.02\r\n";
    let (url, server) = serve_one("{}", csv);
    let client = client_for(url);
    let response = crate::http::block_on(async move {
        client
            .private_request(
                "get_futures_account_log_csv",
                pairs(&[("conversion_details", "true")]),
            )
            .await
    })
    .unwrap();
    assert_eq!(response.data.as_str(), Some(csv));
    let (head, _) = server.join().unwrap();
    assert!(head.contains("GET /api/history/v3/accountlogcsv?conversion_details=true"));
    assert!(head.to_ascii_lowercase().contains("accept: text/csv"));
    assert!(head.to_ascii_lowercase().contains("authent:"));
}

#[test]
fn display_name_balances_and_asset_class_open_orders_reach_the_wire() {
    // Change log 2026-12-01: Balance takes assetVersion=1; OpenOrders documents aclass.
    for (name, params, expected) in [
        (
            "get_spot_account_balance",
            vec![("assetVersion", "1")],
            "assetVersion=1",
        ),
        (
            "get_spot_open_orders",
            vec![("aclass", "tokenized_asset")],
            "aclass=tokenized_asset",
        ),
    ] {
        let (url, server) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
        let client = client_for(url);
        crate::http::block_on(async move { client.private_request(name, pairs(&params)).await })
            .expect(name);
        let (_, body) = server.join().expect("server");
        assert!(body.contains(expected), "{name}: {body}");
    }
    let client = client_for("http://127.0.0.1:9".to_string());
    let error = crate::http::block_on(async move {
        client
            .private_request("get_spot_account_balance", pairs(&[("assetVersion", "2")]))
            .await
    })
    .expect_err("assetVersion is 1 only");
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{error}"
    );
}

#[test]
fn instrument_definitions_send_the_documented_json_body() {
    // US Perps REST: PUT /0/public/InstrumentDefinitions, public, optional JSON body.
    let (url, server) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .public_request(
                "get_instrument_definitions",
                pairs(&[
                    ("cursor", "token-1"),
                    ("limit", "2"),
                    ("instrument_ids", "411418695325365121"),
                    ("instrument_ids", "3709947118148701877"),
                ]),
            )
            .await
    })
    .expect("instrument definitions");
    let (head, body) = server.join().expect("server");
    assert!(
        head.starts_with("PUT /0/public/InstrumentDefinitions HTTP/1.1"),
        "{head}"
    );
    assert!(!head.to_ascii_lowercase().contains("api-sign:"), "{head}");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&body).expect("json body"),
        serde_json::json!({
            "cursor": "token-1",
            "limit": 2,
            "instrument_ids": ["411418695325365121", "3709947118148701877"],
        })
    );
    let thousand_and_one = vec![("instrument_ids", "1"); 1001];
    for params in [
        vec![("limit", "0")],
        vec![("limit", "1001")],
        vec![("cursor", "")],
        vec![("instrument_ids", "12a")],
        vec![("limit", "1"), ("limit", "2")],
        vec![("symbol", "XBTUSD")],
        thousand_and_one,
    ] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let shown = format!("{:?}", &params[..params.len().min(2)]);
        let params = pairs(&params);
        let error = crate::http::block_on(async move {
            client
                .public_request("get_instrument_definitions", params)
                .await
        })
        .expect_err(&shown);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{shown}: {error}"
        );
    }
}

#[test]
fn ohlc_takes_synthetic_pairs_and_the_other_spot_routes_do_not() {
    // Spot OpenAPI (2026-12-05): OHLC asset_class lists tokenized_asset and synthetic_pair;
    // Depth, Trades and Spread still list tokenized_asset only.
    let (url, server) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .public_request(
                "get_spot_kline",
                pairs(&[("pair", "KSMUSDT"), ("asset_class", "synthetic_pair")]),
            )
            .await
    })
    .expect("get_spot_kline");
    let (head, _) = server.join().expect("server");
    assert!(head.contains("asset_class=synthetic_pair"), "{head}");
    for name in [
        "get_spot_orderbook",
        "get_spot_public_trades",
        "get_spot_spread",
    ] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let error = crate::http::block_on(async move {
            client
                .public_request(
                    name,
                    pairs(&[("pair", "KSMUSDT"), ("asset_class", "synthetic_pair")]),
                )
                .await
        })
        .expect_err(name);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{name}: {error}"
        );
    }
}

#[test]
fn partner_broker_and_trade_filters_reach_the_wire() {
    // Change log 2026-05-07: AddOrderBatch takes `broker`; the Futures OpenAPI lists `broker`
    // on batchorder and the boolean `includeMTFData` on the public trade history.
    let orders = r#"[{"ordertype":"limit","type":"buy","volume":"1","price":"10"},{"ordertype":"limit","type":"sell","volume":"1","price":"20"}]"#;
    let (url, server) = serve_one(r#"{"error":[],"result":{}}"#, "{}");
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .private_request(
                "place_spot_batch_orders",
                pairs(&[
                    ("product_symbol", "BTC-USD-SPOT"),
                    ("orders", orders),
                    ("broker", "IIBAN-1"),
                ]),
            )
            .await
    })
    .expect("spot batch");
    let (_, body) = server.join().expect("server");
    let body: serde_json::Value = serde_json::from_str(&body).expect("json body");
    assert_eq!(body["broker"], "IIBAN-1");

    let (url, server) = serve_one("{}", r#"{"result":"success"}"#);
    let client = client_for(url);
    let instruction = r#"[{"order":"cancel","order_id":"abc"}]"#;
    crate::http::block_on(async move {
        client
            .private_request(
                "manage_futures_batch_orders",
                pairs(&[("orders", instruction), ("broker", "IIBAN-1")]),
            )
            .await
    })
    .expect("futures batch");
    let (head, body) = server.join().expect("server");
    assert!(
        format!("{head}\n{body}").contains("broker=IIBAN-1"),
        "{head}\n{body}"
    );

    let (url, server) = serve_one("{}", r#"{"result":"success","history":[]}"#);
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .public_request(
                "get_futures_public_trades",
                pairs(&[
                    ("product_symbol", "BTC-USD-SWAP"),
                    ("includeMTFData", "false"),
                ]),
            )
            .await
    })
    .expect("trades");
    let (head, _) = server.join().expect("server");
    assert!(
        head.lines()
            .next()
            .unwrap_or_default()
            .contains("includeMTFData=false")
    );

    let client = client_for("http://127.0.0.1:9".to_string());
    let error = crate::http::block_on(async move {
        client
            .public_request(
                "get_futures_public_trades",
                pairs(&[
                    ("product_symbol", "BTC-USD-SWAP"),
                    ("includeMTFData", "yes"),
                ]),
            )
            .await
    })
    .expect_err("non-boolean includeMTFData");
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{error}"
    );
}

#[test]
fn leverage_preference_sends_the_documented_margin_mode() {
    // Futures OpenAPI: maxLeverage with marginMode=cross caps a cross position; without
    // marginMode the contract is isolated at maxLeverage; without maxLeverage it is plain cross.
    #[allow(clippy::type_complexity)]
    let cases: [(&str, Option<&str>, &[&str], &[&str]); 3] = [
        (
            "cross",
            Some("3"),
            &["marginMode=cross", "maxLeverage=3"],
            &[],
        ),
        ("isolated", Some("3"), &["maxLeverage=3"], &["marginMode"]),
        (
            "cross",
            None,
            &["symbol=PF_XBTUSD"],
            &["marginMode", "maxLeverage"],
        ),
    ];
    for (mode, leverage, expected, unexpected) in cases {
        let (url, server) = serve_one("{}", r#"{"result":"success"}"#);
        let client = client_for(url);
        let mut params = vec![("product_symbol", "BTC-USD-SWAP"), ("margin_mode", mode)];
        if let Some(leverage) = leverage {
            params.push(("maxLeverage", leverage));
        }
        let params = pairs(&params);
        crate::http::block_on(async move {
            client
                .private_request("set_futures_leverage_preference", params)
                .await
        })
        .expect("leverage preference");
        let (head, _) = server.join().expect("server");
        let line = head.lines().next().unwrap_or_default().to_string();
        assert!(line.starts_with("PUT "), "{line}");
        for part in expected {
            assert!(line.contains(part), "{mode}: {line}");
        }
        for part in unexpected {
            assert!(!line.contains(part), "{mode}: {line}");
        }
    }
    let client = client_for("http://127.0.0.1:9".to_string());
    let error = crate::http::block_on(async move {
        client
            .private_request(
                "set_futures_leverage_preference",
                pairs(&[
                    ("product_symbol", "BTC-USD-SWAP"),
                    ("margin_mode", "isolated"),
                ]),
            )
            .await
    })
    .expect_err("isolated without maxLeverage");
    assert!(
        matches!(error, crate::DcexError::InvalidInput(_)),
        "{error}"
    );
}

#[test]
fn closed_strategies_limit_follows_the_documented_range() {
    // Docs: GetClosedStrategies `limit` is 1..=100.
    for limit in ["0", "101"] {
        let client = client_for("http://127.0.0.1:9".to_string());
        let error = crate::http::block_on(async move {
            client
                .private_request("get_spot_closed_strategies", pairs(&[("limit", limit)]))
                .await
        })
        .expect_err(limit);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{limit}: {error}"
        );
    }
}

const CUSTODY_WITHDRAWAL: &str = r#"{"type":"request_withdrawal","version":1,"vault_id":"VABCDEF234567A","asset":"BTC","asset_class":"currency","amount":"0.5","address_name":"cold-wallet","fee_amount":"0.0001","fee_asset":"BTC","fee_asset_class":"currency","fee_included":false,"fee_level":"normal","fee_quote_id":"fee-quote-1"}"#;
const CUSTODY_TASK: &str = "550e8400-e29b-41d4-a716-446655440000";

#[test]
fn custody_requests_sign_the_sent_target_and_body() {
    // Custody v0 authentication guide: api-key, api-nonce and api-sign over the exact path
    // and query and the exact body bytes. Arrays send one query key per value (form style
    // with explode), IIBAN path spaces are %20, and a POST without fields sends `{}`.
    let header = |head: &str, name: &str| {
        head.lines()
            .find_map(|line| {
                let (key, value) = line.split_once(':')?;
                key.eq_ignore_ascii_case(name)
                    .then(|| value.trim().to_string())
            })
            .unwrap_or_default()
    };
    let instructions = format!("[{CUSTODY_WITHDRAWAL}]");
    let task_body = format!(r#"{{"duration_seconds":3600,"instructions":[{CUSTODY_WITHDRAWAL}]}}"#);
    let cases = [
        (
            "get_custody_organization_balances",
            vec![("org_iiban", "ABCD EFGH IJKL MNOP"), ("quote_asset", "USD")],
            "GET /v0/insto/custody/organizations/ABCD%20EFGH%20IJKL%20MNOP/balances?quote_asset=USD",
            "",
        ),
        (
            "get_custody_tasks",
            vec![
                ("state", r#"["pending","approved"]"#),
                ("limit", "50"),
                ("org_iiban", "ABCD EFGH IJKL MNOP"),
            ],
            "GET /v0/insto/custody/tasks?org_iiban=ABCD%20EFGH%20IJKL%20MNOP&limit=50&state=pending&state=approved",
            "",
        ),
        (
            "create_custody_deposit_address",
            vec![
                ("vault_id", "VABCDEF234567A"),
                ("method_id", "11111111-1111-1111-1111-111111111111"),
            ],
            "POST /v0/insto/custody/vaults/VABCDEF234567A/deposit-methods/11111111-1111-1111-1111-111111111111/addresses",
            "{}",
        ),
        (
            "create_custody_task",
            vec![
                ("instructions", instructions.as_str()),
                ("duration_seconds", "3600"),
            ],
            "POST /v0/insto/custody/tasks",
            task_body.as_str(),
        ),
    ];
    for (name, params, target, body) in cases {
        let (url, server) = serve_one("{}", "[]");
        let client = client_for(url);
        let params = pairs(&params);
        crate::http::block_on(async move { client.private_request(name, params).await })
            .expect(name);
        let (head, sent) = server.join().expect("server");
        assert!(
            head.starts_with(&format!("{target} HTTP/1.1")),
            "{name}: {head}"
        );
        if body.is_empty() {
            assert!(sent.is_empty(), "{name}: {sent}");
        } else {
            assert_eq!(
                serde_json::from_str::<serde_json::Value>(&sent).expect("json body"),
                serde_json::from_str::<serde_json::Value>(body).expect("expected body"),
                "{name}"
            );
        }
        let path = target.split_once(' ').expect("target").1;
        assert_eq!(header(&head, "api-key"), "spot-key", "{name}");
        assert_eq!(
            header(&head, "api-sign"),
            spot_signature(path, &header(&head, "api-nonce"), &sent, SECRET).expect("signature"),
            "{name}"
        );
        assert!(header(&head, "api-otp").is_empty(), "{name}");
        assert!(header(&head, "authent").is_empty(), "{name}");
    }
}

#[test]
fn custody_inputs_follow_the_documented_shapes() {
    let without_fee_level = CUSTODY_WITHDRAWAL.replace(r#","fee_level":"normal""#, "");
    let missing_fee_level = format!("[{without_fee_level}]");
    let unknown_type = CUSTODY_WITHDRAWAL.replace("request_withdrawal", "request_staking");
    let unknown_type = format!("[{unknown_type}]");
    let numeric_amount = CUSTODY_WITHDRAWAL.replace(r#""amount":"0.5""#, r#""amount":0.5"#);
    let numeric_amount = format!("[{numeric_amount}]");
    let cases = [
        // Tasks are raised from one or more instructions, each a documented variant.
        ("create_custody_task", vec![("instructions", "[]")]),
        (
            "create_custody_task",
            vec![("instructions", unknown_type.as_str())],
        ),
        (
            "create_custody_task",
            vec![("instructions", missing_fee_level.as_str())],
        ),
        (
            "create_custody_task",
            vec![("instructions", numeric_amount.as_str())],
        ),
        // Timestamps are RFC 3339 UTC with the Z offset; task ids are approval UUIDs.
        (
            "get_custody_tasks",
            vec![("created_at_from", "2026-01-15T12:34:56+00:00")],
        ),
        ("get_custody_tasks", vec![("id", r#"["T123"]"#)]),
        ("get_custody_tasks", vec![("state", r#"["open"]"#)]),
        ("get_custody_task", vec![("task_id", "T123")]),
        (
            "review_custody_task",
            vec![("task_id", CUSTODY_TASK), ("type", "maybe")],
        ),
        // Path identifiers stay inside their segment.
        (
            "get_custody_organization_balances",
            vec![("org_iiban", "ABCD/EFGH")],
        ),
        (
            "get_custody_organization_balances",
            vec![("org_iiban", "ABCD  EFGH")],
        ),
        ("get_custody_vault", vec![("vault_id", "V1?x=1")]),
        // An asset filter needs its asset class.
        (
            "get_custody_withdrawal_methods",
            vec![("vault_id", "VABCDEF234567A"), ("asset", "BTC")],
        ),
        ("get_custody_vaults", vec![("name_match", "fuzzy")]),
    ];
    for (name, params) in cases {
        let client = client_for("http://127.0.0.1:9".to_string());
        let shown = format!("{name} {params:?}");
        let params = pairs(&params);
        let error =
            crate::http::block_on(async move { client.private_request(name, params).await })
                .expect_err(&shown);
        assert!(
            matches!(error, crate::DcexError::InvalidInput(_)),
            "{shown}: {error}"
        );
    }
}

#[test]
fn custody_assets_are_public() {
    // insto-custody-rest.yaml: GET /v0/insto/custody/assets needs no authentication.
    let (url, server) = serve_one("{}", "[]");
    let client = client_for(url);
    crate::http::block_on(async move {
        client
            .public_request("get_custody_assets", Vec::new())
            .await
    })
    .expect("custody assets");
    let (head, _) = server.join().expect("server");
    assert!(
        head.starts_with("GET /v0/insto/custody/assets HTTP/1.1"),
        "{head}"
    );
    assert!(!head.to_ascii_lowercase().contains("api-sign:"), "{head}");
}

#[tokio::test]
async fn every_typed_wrapper_reaches_dispatch() {
    // The typed Rust methods must reach the same dispatch Python calls by name.
    let url = crate::exchanges::wrapper_dispatch::instant_server();
    let client = client_for(url.clone());
    crate::exchanges::wrapper_dispatch::assert_dispatch(
        "kraken",
        "KrakenClient",
        |name, public, params| {
            let client = &client;
            async move {
                if public {
                    client.public_request(name, params).await
                } else {
                    client.private_request(name, params).await
                }
            }
        },
    )
    .await;
}
