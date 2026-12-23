use super::client::KrakenClient;

crate::exchanges::impl_exchange_method_wrappers! {
    KrakenClient;
    public [
get_futures_market_analytics(symbol => "symbol",analytics_type => "analytics_type",since => "since",interval => "interval"),
get_futures_ticker(symbol => "symbol"),
get_spot_post_trade_data(),
get_spot_pre_trade_data(symbol => "symbol"),
get_spot_grouped_orderbook(product_symbol => "product_symbol"),
get_spot_maintenance_schedule(),
get_futures_instrument_status(product_symbol => "product_symbol"),
get_futures_instrument_statuses(),
        get_futures_funding_history(product_symbol => "product_symbol"),
        get_futures_instruments(),
        get_futures_kline(product_symbol => "product_symbol", timeframe => "timeframe"),
        get_futures_orderbook(product_symbol => "product_symbol"),
        get_futures_public_trades(product_symbol => "product_symbol"),
        get_futures_tickers(),
        get_server_time(),
        get_spot_system_status(),
        get_instrument_definitions(),
        get_custody_assets(),
        get_spot_assets(),
        get_spot_asset_pairs(),
        get_spot_spread(product_symbol => "product_symbol"),
        get_spot_kline(product_symbol => "product_symbol"),
        get_spot_orderbook(product_symbol => "product_symbol"),
        get_spot_public_trades(product_symbol => "product_symbol"),
        get_spot_ticker(),
    ];
    private [
delete_spot_export_report(id => "id",report_action => "type"),
get_spot_export_status(report => "report"),
request_spot_export_report(report => "report",description => "description"),
simulate_futures_portfolio(portfolio => "json"),
/// Kraken's implied volatility of each option at the given price; `request` is the JSON body
/// `{"options": [{"instrument", "price"}, ...]}` with at most 500 options.
simulate_futures_option_iv(request => "json"),
check_futures_api_key(),
get_futures_pnl_preferences(),
/// Sets the account-wide PnL currency; add `.param("symbol", ..)` to set one market's instead.
set_futures_pnl_preference(pnl_preference => "pnlPreference"),
/// Removes the account-wide PnL currency preference, or one market's with `.param("symbol", ..)`.
delete_futures_pnl_preference(),
get_futures_options_mm_greek_limits(),
set_futures_options_mm_greek_limits(currency => "currency"),
delete_futures_options_mm_greek_limits(),
/// Kraken deprecated GET /derivatives/api/v3/transfers and removes it on 2026-11-30.
get_futures_transfers(),
create_spot_subaccount(username => "username",email => "email"),
get_futures_subaccounts(),
get_spot_api_key_info(),
get_spot_credit_lines(),
get_spot_order_amends(order_id => "order_id"),
get_spot_wallet_accounts(),
get_spot_ledger_entries(ledger_ids => "id"),
get_futures_portfolio_margin_parameters(),
get_futures_unwind_queue(),
get_futures_notifications(),
get_futures_self_trade_strategy(),
set_futures_self_trade_strategy(strategy => "strategy"),
get_futures_trading_instruments(),
get_futures_subaccount_trading_status(subaccount_uid => "subaccountUid"),
set_futures_subaccount_trading_status(subaccount_uid => "subaccountUid",trading_enabled => "tradingEnabled"),
get_spot_trades_info(txid => "txid"),
get_futures_account_log_csv(),
get_futures_account_log(),
get_futures_execution_events(),
get_futures_order_events(),
get_futures_position_events(),
get_futures_trigger_events(),
/// Kraken's record of the account's REST requests and responses (`futures-history-rest.yaml`).
get_futures_rest_transactions(),
get_spot_deposit_addresses(asset => "asset",method => "method"),
get_spot_deposit_methods(asset => "asset"),
transfer_spot_sub_account(asset => "asset",amount => "amount",from_account => "from",to_account => "to"),
transfer_futures_sub_account(from_user => "fromUser",to_user => "toUser",from_account => "fromAccount",to_account => "toAccount",unit => "unit",amount => "amount"),
get_spot_deposit_status(),
get_spot_level3_orderbook(product_symbol => "product_symbol"),



        get_spot_extended_balance(),
        get_futures_leverage_preferences(),
        set_futures_leverage_preference(product_symbol => "product_symbol", margin_mode => "margin_mode"),
        cancel_futures_all_orders(),
        cancel_futures_all_orders_after(timeout => "timeout"),
        cancel_futures_order(),
        edit_futures_order(order_id => "orderId"),
        cancel_spot_all_orders(),
        cancel_spot_all_orders_after(timeout => "timeout"),
        cancel_spot_order(),
        amend_spot_order(txid => "txid"),

        get_futures_accounts(),
        get_futures_fills(),
        get_futures_open_orders(),
        get_futures_open_positions(),
        get_futures_order_status(),
        get_spot_account_balance(),
        get_spot_closed_orders(),
        get_spot_ledgers(),
        get_spot_open_orders(),
        get_spot_open_positions(),
        get_spot_orders(txid => "txid"),
        get_spot_trade_balance(),
        get_spot_trade_history(),
        get_spot_trade_volume(),
        get_spot_websocket_token(),
        get_earn_strategies(),
        get_earn_allocations(),
        allocate_earn_funds(strategy_id => "strategy_id", amount => "amount"),
        deallocate_earn_funds(strategy_id => "strategy_id", amount => "amount"),
        get_earn_allocation_status(strategy_id => "strategy_id"),
        get_earn_deallocation_status(strategy_id => "strategy_id"),
        place_futures_limit_buy_order(product_symbol => "product_symbol", size => "size", price => "price"),
        place_futures_limit_order(product_symbol => "product_symbol", side => "side", size => "size", price => "price"),
        place_futures_limit_sell_order(product_symbol => "product_symbol", size => "size", price => "price"),
        place_futures_market_buy_order(product_symbol => "product_symbol", size => "size"),
        place_futures_market_order(product_symbol => "product_symbol", side => "side", size => "size"),
        place_futures_market_sell_order(product_symbol => "product_symbol", size => "size"),
        place_futures_order(product_symbol => "product_symbol", side => "side", order_type => "orderType", size => "size"),
        place_futures_post_only_limit_buy_order(product_symbol => "product_symbol", size => "size", price => "price"),
        place_futures_post_only_limit_order(product_symbol => "product_symbol", side => "side", size => "size", price => "price"),
        place_futures_post_only_limit_sell_order(product_symbol => "product_symbol", size => "size", price => "price"),
        place_spot_limit_buy_order(product_symbol => "product_symbol", volume => "volume", price => "price"),
        place_spot_limit_order(product_symbol => "product_symbol", side => "type", volume => "volume", price => "price"),
        place_spot_limit_sell_order(product_symbol => "product_symbol", volume => "volume", price => "price"),
        place_spot_market_buy_order(product_symbol => "product_symbol", volume => "volume"),
        place_spot_market_order(product_symbol => "product_symbol", side => "type", volume => "volume"),
        place_spot_market_sell_order(product_symbol => "product_symbol", volume => "volume"),
        place_spot_order(product_symbol => "product_symbol", side => "type", ordertype => "ordertype", volume => "volume"),
        place_spot_post_only_limit_buy_order(product_symbol => "product_symbol", volume => "volume", price => "price"),
        place_spot_post_only_limit_order(product_symbol => "product_symbol", side => "type", volume => "volume", price => "price"),
        place_spot_post_only_limit_sell_order(product_symbol => "product_symbol", volume => "volume", price => "price"),

    ];
}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [];private [get_withdrawal_addresses(),
get_withdrawal_information(asset => "asset",key => "key",amount => "amount"),
get_withdrawal_methods(),
get_withdrawal_status(),];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [];private [edit_spot_order(pair => "pair",txid => "txid")];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_chart_types()];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_chart_markets(tick_type => "tick_type")];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_chart_resolutions(tick_type => "tick_type",symbol => "symbol")];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_market_executions(tradeable => "tradeable")];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_market_orders(tradeable => "tradeable")];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_market_price(tradeable => "tradeable")];private [];}

crate::exchanges::impl_exchange_method_wrappers! {@extend;KrakenClient;public [get_futures_liquidity_pool_statistics(since => "since",interval => "interval")];private [];}

mod business_methods {
    use crate::exchanges::kraken::KrakenClient;
    crate::exchanges::impl_exchange_method_wrappers! {
        @extend; KrakenClient; public []; private [
            get_affiliate_daily_activity(),
            get_affiliate_cpa_progress(iiban => "iiban"),
            get_affiliate_payout_history(),
            add_assignment_program(contract_type => "contractType", accept_long => "acceptLong", accept_short => "acceptShort", time_frame => "timeFrame", enabled => "enabled"),
            delete_assignment_program(assignment_id => "id"),
            get_assignment_program_history(),
            get_assignment_program_current(),
            add_spot_strategy(strategy_type => "strategy_type", symbol => "symbol", asset_class => "asset_class", side => "side", volume => "volume", ordertype => "ordertype", expiretm => "expiretm"),
            cancel_spot_strategy(strategy_id => "strategy_id"),
            get_spot_open_strategies(),
            query_spot_strategies(strategy_ids => "strategy_ids"),
            get_spot_closed_strategies(),
            get_futures_transfer_assets(),
            get_spot_account_transfers(),
            /// Moves funds between accounts of one owner on submit; read `status` in the
            /// response. Set `.param("Idempotency-Key", uuid)` to make a retry safe.
            create_spot_account_transfer(from => "from", to => "to", amount => "amount"),
            calculate_funding_fees(method_id => "method_id", amount => "amount"),
            claim_funding_deposit_address(body => "body"),
            create_funding_address(body => "body"),
            /// API withdrawals and external transfers have no second confirmation; they execute on submit.
            create_funding_withdrawal(body => "body"),
            delete_funding_address(address_id => "id"),
            get_funding_addresses(),
            get_funding_assets(direction => "direction"),
            get_funding_deposit_addresses(),
            get_funding_deposit_limits(asset_class => "asset_class", asset => "asset"),
            get_funding_deposits(),
            get_funding_methods(direction => "direction"),
            get_funding_networks(),
            get_funding_withdrawal_limits(asset_class => "asset_class", asset => "asset"),
            get_funding_withdrawals(),
            update_funding_address(address_id => "id", body => "body"),
            cancel_spot_withdrawal(asset => "asset", refid => "refid"),
            /// API withdrawals and external transfers have no second confirmation; they execute on submit.
            create_spot_withdrawal(asset => "asset", key => "key", amount => "amount"),
            accept_rfq_offer(rfq_uid => "rfqUid"),
            cancel_user_rfq(rfq_uid => "rfqUid"),
            cancel_rfq_offer(rfq_uid => "rfqUid"),
            create_user_rfq(request => "json"),
            get_open_rfqs(),
            get_closed_rfq_offers(),
            get_open_rfq_offers(),
            get_open_rfqs_for_account(),
            place_rfq_offer(rfq_uid => "rfqUid"),
            get_rfq(rfq_uid => "rfqUid"),
            delete_rfq_assignment_max_leverage(),
            get_rfq_assignment_max_leverage(),
            update_rfq_assignment_max_leverage(max_leverage => "maxLeverage"),
            /// Requests an OTC quote; add `.param("amount", ..)` for a base amount or
            /// `.param("total", ..)` for a quote total, exactly one of them.
            create_otc_quote_request(base => "base", quote => "quote", side => "type"),
            update_otc_quote(quote_id => "quote_id", status => "status"),
            get_otc_pairs(),
            get_otc_active_quotes(),
            get_otc_historical_quotes(),
            get_otc_exposures(),
            get_otc_spot_trade_history(start_date => "start_date", end_date => "end_date"),
            get_otc_options_trade_history(start_date => "start_date", end_date => "end_date"),
            check_otc_client(),
            get_prime_settlement_batch(batch_id => "batch_id"),
            get_prime_settlement_batches(),
            create_prime_settlement_batch(),
            /// Starts the transfer that settles an outgoing leg of a confirmed batch.
            settle_prime_settlement_batch_asset(batch_id => "batch_id", asset => "asset"),
            create_pay_request(amount => "amount", asset => "asset", external_id => "external_id"),
            cancel_pay_request(external_id => "external_id"),
            /// Pay transfers have no second confirmation; they execute on submit.
            create_pay_transfer(amount => "amount", asset => "asset", to => "to", external_id => "external_id"),
            cancel_pay_transfer(external_id => "external_id"),
            /// Paylinks need the withdraw permission and execute on submit; cancel_pay_transfer
            /// cancels one that is still unclaimed.
            create_paylink_code(amount => "amount", asset => "asset", external_id => "external_id"),
            get_paylink_code(external_id => "external_id"),
            get_paylink_config(),
            get_custody_vaults(),
            get_custody_organizations(),
            get_custody_organization_balances(org_iiban => "org_iiban"),
            get_custody_tasks(),
            /// Raises a pending approval task; `instructions` is the JSON array of typed
            /// instructions, which execute once the vault's quorum approves the task.
            create_custody_task(instructions => "instructions"),
            get_custody_task_activities(),
            get_custody_task(task_id => "task_id"),
            get_custody_task_activity(activity_id => "activity_id"),
            /// `decision` is `approve` or `deny`; an approval can complete the quorum and
            /// execute the task.
            review_custody_task(task_id => "task_id", decision => "type"),
            get_custody_vault(vault_id => "vault_id"),
            get_custody_vault_balance(vault_id => "vault_id"),
            get_custody_vault_policies(vault_id => "vault_id"),
            get_custody_vault_assets(vault_id => "vault_id"),
            get_custody_vault_asset_balances(vault_id => "vault_id"),
            get_custody_deposit_methods(vault_id => "vault_id"),
            get_custody_deposit_addresses(vault_id => "vault_id", method_id => "method_id"),
            create_custody_deposit_address(vault_id => "vault_id", method_id => "method_id"),
            get_custody_deposit_info(vault_id => "vault_id", asset => "asset", asset_class => "asset_class"),
            get_custody_transactions(vault_id => "vault_id"),
            get_custody_transaction(vault_id => "vault_id", transaction_id => "transaction_id"),
            get_custody_whitelist_addresses(vault_id => "vault_id"),
            get_custody_withdrawal_methods(vault_id => "vault_id"),
            get_custody_withdrawal_info(vault_id => "vault_id", asset => "asset", asset_class => "asset_class"),
            create_custody_withdrawal_fee_quote(vault_id => "vault_id", asset => "asset", asset_class => "asset_class", amount => "amount"),
        ];
    }
}
