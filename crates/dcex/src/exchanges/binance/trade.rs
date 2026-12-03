use super::client::{BinanceClient, BinanceMarket};
use super::endpoints::*;
use super::params::{
    BinanceAccountTradesParams, BinanceAlgoOrderLookupParams, BinanceAllFuturesAlgoOrdersParams,
    BinanceAllOpenOrdersParams, BinanceAllOrdersParams, BinanceLimitOrderParams,
    BinanceMarketOrderParams, BinanceOpenFuturesAlgoOrdersParams, BinanceOrderLookupParams,
    BinancePostOnlyOrderParams, is_canonical_product_symbol, market_for_product_symbol_fallback,
    market_from_type, normalize_order_side, push_optional,
};
use crate::exchange::ValidatedResponse;
use crate::http::HttpMethod;
use crate::{DcexError, Result};

impl BinanceClient {
    pub async fn set_leverage(
        &self,
        product_symbol: &str,
        leverage: &str,
    ) -> Result<ValidatedResponse> {
        self.request(
            HttpMethod::Post,
            BinanceMarket::Futures,
            FUTURES_LEVERAGE,
            vec![
                (
                    "symbol".to_string(),
                    self.exchange_symbol_for(
                        product_symbol,
                        super::client::BinanceMarket::Futures,
                    )?,
                ),
                ("leverage".to_string(), leverage.to_string()),
            ],
            true,
        )
        .await
    }

    pub fn place_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("type".to_string(), order_type.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
        extra_params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            return self
                .send_place_equity_order(product_symbol, side, order_type, extra_params)
                .await;
        }
        validate_order_flags(market, &extra_params)?;
        if market == BinanceMarket::Spot {
            let mut checked = extra_params.clone();
            checked.push(("side".to_string(), side.to_string()));
            validate_quote_notional_limits(&checked)?;
        }
        if market == BinanceMarket::Futures && is_futures_conditional_order(order_type) {
            return self
                .send_place_futures_algo_order(
                    product_symbol,
                    side,
                    order_type,
                    "CONDITIONAL",
                    futures_algo_params(extra_params),
                )
                .await;
        }
        self.order_request(
            HttpMethod::Post,
            product_symbol,
            false,
            side,
            order_type,
            extra_params,
        )
        .await
    }

    pub fn test_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "test_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("type".to_string(), order_type.to_string()),
            ],
        )
    }

    pub(super) async fn send_test_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
        extra_params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            return Err(DcexError::InvalidInput(
                "Binance does not provide a test-order endpoint for Equity orders.".to_string(),
            ));
        }
        if market == BinanceMarket::Futures && is_futures_conditional_order(order_type) {
            return Err(DcexError::InvalidInput(
                "Binance does not provide a test endpoint for USD-M futures conditional algo orders."
                    .to_string(),
            ));
        }
        validate_order_flags(market, &extra_params)?;
        if market == BinanceMarket::Spot {
            let mut checked = extra_params.clone();
            checked.push(("side".to_string(), side.to_string()));
            validate_quote_notional_limits(&checked)?;
        }
        self.order_request(
            HttpMethod::Post,
            product_symbol,
            true,
            side,
            order_type,
            extra_params,
        )
        .await
    }

    pub fn place_futures_algo_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
        algo_type: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_futures_algo_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("type".to_string(), order_type.to_string()),
                ("algoType".to_string(), algo_type.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_futures_algo_order(
        &self,
        product_symbol: &str,
        side: &str,
        order_type: &str,
        algo_type: &str,
        extra_params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let mut params = vec![
            ("algoType".to_string(), algo_type.to_string()),
            (
                "symbol".to_string(),
                self.exchange_symbol_for(product_symbol, super::client::BinanceMarket::Futures)?,
            ),
            ("side".to_string(), normalize_order_side(side)?),
            ("type".to_string(), order_type.to_string()),
        ];
        params.extend(extra_params);
        self.request(
            HttpMethod::Post,
            BinanceMarket::Futures,
            FUTURES_ALGO_ORDER,
            params,
            true,
        )
        .await
    }

    pub fn cancel_futures_algo_order(&self) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "cancel_futures_algo_order",
            Vec::new(),
        )
    }

    pub fn get_futures_algo_order(&self) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(self, "get_futures_algo_order", Vec::new())
    }

    pub fn get_all_open_futures_algo_orders(
        &self,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_all_open_futures_algo_orders",
            Vec::new(),
        )
    }

    pub(super) async fn send_get_all_open_futures_algo_orders(
        &self,
        request: BinanceOpenFuturesAlgoOrdersParams<'_>,
    ) -> Result<ValidatedResponse> {
        let mut params = Vec::new();
        if let Some(product_symbol) = request.product_symbol {
            params.push((
                "symbol".to_string(),
                self.exchange_symbol_for(product_symbol, super::client::BinanceMarket::Futures)?,
            ));
        }
        push_optional(&mut params, "algoType", request.algo_type);
        push_optional(&mut params, "algoId", request.algo_id);
        self.request(
            HttpMethod::Get,
            BinanceMarket::Futures,
            FUTURES_OPEN_ALGO_ORDERS,
            params,
            true,
        )
        .await
    }

    pub fn get_all_futures_algo_orders(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_all_futures_algo_orders",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub(super) async fn send_get_all_futures_algo_orders(
        &self,
        product_symbol: &str,
        request: BinanceAllFuturesAlgoOrdersParams<'_>,
    ) -> Result<ValidatedResponse> {
        let mut params = vec![(
            "symbol".to_string(),
            self.exchange_symbol_for(product_symbol, super::client::BinanceMarket::Futures)?,
        )];
        push_optional(&mut params, "algoId", request.algo_id);
        push_optional(&mut params, "startTime", request.start_time);
        push_optional(&mut params, "endTime", request.end_time);
        push_optional(&mut params, "limit", request.limit);
        self.request(
            HttpMethod::Get,
            BinanceMarket::Futures,
            FUTURES_ALL_ALGO_ORDERS,
            params,
            true,
        )
        .await
    }

    pub async fn cancel_all_open_futures_algo_orders(
        &self,
        product_symbol: &str,
    ) -> Result<ValidatedResponse> {
        self.request(
            HttpMethod::Delete,
            BinanceMarket::Futures,
            FUTURES_CANCEL_ALL_OPEN_ALGO_ORDERS,
            vec![(
                "symbol".to_string(),
                self.exchange_symbol_for(product_symbol, super::client::BinanceMarket::Futures)?,
            )],
            true,
        )
        .await
    }

    pub fn place_market_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_market_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("quantity".to_string(), quantity.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_market_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
        request: BinanceMarketOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        let mut params = vec![("quantity".to_string(), quantity.to_string())];
        push_optional(&mut params, "positionSide", request.position_side);
        push_optional(&mut params, "reduceOnly", request.reduce_only);
        push_optional(&mut params, "newOrderRespType", request.new_order_resp_type);
        self.send_place_order(product_symbol, side, "MARKET", params)
            .await
    }

    pub fn place_market_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_market_buy_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_market_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        request: BinanceMarketOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_market_order(product_symbol, "BUY", quantity, request)
            .await
    }

    pub fn place_market_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_market_sell_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_market_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        request: BinanceMarketOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_market_order(product_symbol, "SELL", quantity, request)
            .await
    }

    pub fn place_limit_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_limit_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
                ("timeInForce".to_string(), time_in_force.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_limit_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
        request: BinanceLimitOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        let mut params = vec![
            ("quantity".to_string(), quantity.to_string()),
            ("price".to_string(), price.to_string()),
            ("timeInForce".to_string(), time_in_force.to_string()),
        ];
        push_optional(&mut params, "positionSide", request.position_side);
        push_optional(&mut params, "reduceOnly", request.reduce_only);
        self.send_place_order(product_symbol, side, "LIMIT", params)
            .await
    }

    pub fn place_limit_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_limit_buy_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
                ("timeInForce".to_string(), time_in_force.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_limit_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
        request: BinanceLimitOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_limit_order(
            product_symbol,
            "BUY",
            quantity,
            price,
            time_in_force,
            request,
        )
        .await
    }

    pub fn place_limit_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_limit_sell_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
                ("timeInForce".to_string(), time_in_force.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_limit_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        time_in_force: &str,
        request: BinanceLimitOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_limit_order(
            product_symbol,
            "SELL",
            quantity,
            price,
            time_in_force,
            request,
        )
        .await
    }

    pub fn place_post_only_limit_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
        price: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_post_only_limit_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("side".to_string(), side.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_post_only_limit_order(
        &self,
        product_symbol: &str,
        side: &str,
        quantity: &str,
        price: &str,
        request: BinancePostOnlyOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            return Err(DcexError::InvalidInput(
                "Binance Equity does not support post-only orders.".to_string(),
            ));
        }
        if market == BinanceMarket::Spot {
            // Spot LIMIT_MAKER has no position or reduce-only semantics; never drop them.
            if request.position_side.is_some() || request.reduce_only.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Spot post-only (LIMIT_MAKER) orders do not support positionSide or reduceOnly."
                        .to_string(),
                ));
            }
            self.send_place_order(
                product_symbol,
                side,
                "LIMIT_MAKER",
                vec![
                    ("quantity".to_string(), quantity.to_string()),
                    ("price".to_string(), price.to_string()),
                ],
            )
            .await
        } else {
            self.send_place_limit_order(
                product_symbol,
                side,
                quantity,
                price,
                "GTX",
                BinanceLimitOrderParams {
                    position_side: request.position_side,
                    reduce_only: request.reduce_only,
                },
            )
            .await
        }
    }

    pub fn place_post_only_limit_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_post_only_limit_buy_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_post_only_limit_buy_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        request: BinancePostOnlyOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_post_only_limit_order(product_symbol, "BUY", quantity, price, request)
            .await
    }

    pub fn place_post_only_limit_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "place_post_only_limit_sell_order",
            vec![
                ("product_symbol".to_string(), product_symbol.to_string()),
                ("quantity".to_string(), quantity.to_string()),
                ("price".to_string(), price.to_string()),
            ],
        )
    }

    pub(super) async fn send_place_post_only_limit_sell_order(
        &self,
        product_symbol: &str,
        quantity: &str,
        price: &str,
        request: BinancePostOnlyOrderParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_place_post_only_limit_order(product_symbol, "SELL", quantity, price, request)
            .await
    }

    pub fn cancel_order(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "cancel_order",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub fn get_order(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_order",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub fn get_open_orders(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_open_orders",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub(super) async fn send_get_open_orders(
        &self,
        product_symbol: &str,
        request: BinanceOrderLookupParams<'_>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            if request.order_id.is_some() || request.orig_client_order_id.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Equity open-orders does not accept an order identifier; use get_order instead."
                        .to_string(),
                ));
            }
            return self
                .request(
                    HttpMethod::Get,
                    BinanceMarket::Equity,
                    EQUITY_OPEN_ORDERS,
                    Vec::new(),
                    true,
                )
                .await;
        }
        let mut params = vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)];
        let path = if market == BinanceMarket::Spot {
            SPOT_OPEN_ORDERS
        } else if market == BinanceMarket::Options {
            // GET /eapi/v1/openOrders accepts symbol and orderId only.
            if request.orig_client_order_id.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Options open-orders does not accept a client order id; use get_order instead."
                        .to_string(),
                ));
            }
            push_optional(&mut params, "orderId", request.order_id);
            OPTIONS_OPEN_ORDERS
        } else if request.order_id.is_some() || request.orig_client_order_id.is_some() {
            push_optional(&mut params, "orderId", request.order_id);
            push_optional(
                &mut params,
                "origClientOrderId",
                request.orig_client_order_id,
            );
            FUTURES_OPEN_ORDER
        } else {
            FUTURES_OPEN_ORDERS
        };
        self.request(HttpMethod::Get, market, path, params, true)
            .await
    }

    pub fn get_all_open_orders(&self) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(self, "get_all_open_orders", Vec::new())
    }

    pub(super) async fn send_get_all_open_orders(
        &self,
        request: BinanceAllOpenOrdersParams<'_>,
    ) -> Result<ValidatedResponse> {
        // An explicit market_type narrows symbol resolution; otherwise the symbol decides.
        let market = match (request.product_symbol, request.market_type) {
            (Some(product_symbol), Some(market_type)) => {
                let market = market_from_type(market_type)?;
                if self.product_table.is_none()
                    && is_canonical_product_symbol(product_symbol)
                    && market_for_product_symbol_fallback(product_symbol) != market
                {
                    return Err(DcexError::InvalidInput(format!(
                        "Binance product_symbol {product_symbol} does not match market_type={market_type}"
                    )));
                }
                market
            }
            (Some(product_symbol), None) => self.generic_market(product_symbol)?,
            (None, market_type) => market_from_type(market_type.unwrap_or("spot"))?,
        };
        let params = if let Some(product_symbol) = request.product_symbol {
            vec![(
                "symbol".to_string(),
                self.exchange_symbol_for(product_symbol, market)?,
            )]
        } else {
            Vec::new()
        };
        if market == BinanceMarket::Equity {
            return self
                .request(
                    HttpMethod::Get,
                    BinanceMarket::Equity,
                    EQUITY_OPEN_ORDERS,
                    Vec::new(),
                    true,
                )
                .await;
        }
        let path = match market {
            BinanceMarket::Spot => SPOT_OPEN_ORDERS,
            BinanceMarket::Options => OPTIONS_OPEN_ORDERS,
            BinanceMarket::Futures => FUTURES_OPEN_ORDERS,
            BinanceMarket::CoinFutures => {
                return Err(DcexError::InvalidInput(
                    "Binance COIN-M open orders require get_coin_futures_open_orders".to_string(),
                ));
            }
            BinanceMarket::Equity | BinanceMarket::PortfolioMargin => {
                return Err(DcexError::InvalidInput(
                    "unsupported Binance market for get_all_open_orders".to_string(),
                ));
            }
        };
        self.request(HttpMethod::Get, market, path, params, true)
            .await
    }

    pub async fn cancel_all_open_orders(&self, product_symbol: &str) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            return self
                .request(
                    HttpMethod::Post,
                    BinanceMarket::Equity,
                    EQUITY_ORDER_CANCEL_ALL,
                    Vec::new(),
                    true,
                )
                .await;
        }
        let path = match market {
            BinanceMarket::Spot => SPOT_OPEN_ORDERS,
            BinanceMarket::Options => OPTIONS_ALL_OPEN_ORDERS,
            _ => FUTURES_CANCEL_ALL_OPEN_ORDERS,
        };
        self.request(
            HttpMethod::Delete,
            market,
            path,
            vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)],
            true,
        )
        .await
    }

    pub fn get_future_all_order(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_future_all_order",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub(super) async fn send_get_future_all_order(
        &self,
        product_symbol: &str,
        request: BinanceAllOrdersParams<'_>,
    ) -> Result<ValidatedResponse> {
        self.send_get_all_orders(product_symbol, request).await
    }

    pub fn get_all_orders(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_all_orders",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub(super) async fn send_get_all_orders(
        &self,
        product_symbol: &str,
        request: BinanceAllOrdersParams<'_>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            if request.order_id.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Equity order history does not accept orderId; use get_order instead."
                        .to_string(),
                ));
            }
            let start_time = request.start_time.ok_or_else(|| {
                DcexError::InvalidInput(
                    "Binance Equity order history requires startTime.".to_string(),
                )
            })?;
            let end_time = request.end_time.ok_or_else(|| {
                DcexError::InvalidInput(
                    "Binance Equity order history requires endTime.".to_string(),
                )
            })?;
            let mut params = vec![
                ("symbol".to_string(), self.exchange_symbol(product_symbol)?),
                ("startTime".to_string(), start_time.to_string()),
                ("endTime".to_string(), end_time.to_string()),
            ];
            push_optional(&mut params, "size", request.limit);
            return self
                .request(
                    HttpMethod::Get,
                    BinanceMarket::Equity,
                    EQUITY_ORDER_HISTORY,
                    params,
                    true,
                )
                .await;
        }
        let path = if market == BinanceMarket::Spot {
            SPOT_ALL_ORDERS
        } else {
            FUTURES_ALL_ORDERS
        };
        let mut params = vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)];
        push_optional(&mut params, "orderId", request.order_id);
        push_optional(&mut params, "startTime", request.start_time);
        push_optional(&mut params, "endTime", request.end_time);
        push_optional(&mut params, "limit", request.limit);
        self.request(HttpMethod::Get, market, path, params, true)
            .await
    }

    pub fn get_account_trades(
        &self,
        product_symbol: &str,
    ) -> crate::exchanges::ExchangeMethodRequest<'_, Self> {
        crate::exchanges::ExchangeMethodRequest::private(
            self,
            "get_account_trades",
            vec![("product_symbol".to_string(), product_symbol.to_string())],
        )
    }

    pub(super) async fn send_get_account_trades(
        &self,
        product_symbol: &str,
        request: BinanceAccountTradesParams<'_>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            if request.from_id.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Equity trade history does not accept fromId.".to_string(),
                ));
            }
            let start_time = request.start_time.ok_or_else(|| {
                DcexError::InvalidInput(
                    "Binance Equity trade history requires startTime.".to_string(),
                )
            })?;
            let end_time = request.end_time.ok_or_else(|| {
                DcexError::InvalidInput(
                    "Binance Equity trade history requires endTime.".to_string(),
                )
            })?;
            let mut params = vec![
                ("symbol".to_string(), self.exchange_symbol(product_symbol)?),
                ("startTime".to_string(), start_time.to_string()),
                ("endTime".to_string(), end_time.to_string()),
            ];
            push_optional(&mut params, "orderId", request.order_id);
            push_optional(&mut params, "size", request.limit);
            return self
                .request(
                    HttpMethod::Get,
                    BinanceMarket::Equity,
                    EQUITY_TRADE_HISTORY,
                    params,
                    true,
                )
                .await;
        }
        let path = if market == BinanceMarket::Spot {
            SPOT_ACCOUNT_TRADES
        } else {
            FUTURES_ACCOUNT_TRADES
        };
        let mut params = vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)];
        push_optional(&mut params, "orderId", request.order_id);
        push_optional(&mut params, "startTime", request.start_time);
        push_optional(&mut params, "endTime", request.end_time);
        push_optional(&mut params, "fromId", request.from_id);
        push_optional(&mut params, "limit", request.limit);
        self.request(HttpMethod::Get, market, path, params, true)
            .await
    }

    pub async fn get_future_position(&self, product_symbol: &str) -> Result<ValidatedResponse> {
        self.send_get_future_position(Some(product_symbol)).await
    }

    pub(super) async fn send_get_future_position(
        &self,
        product_symbol: Option<&str>,
    ) -> Result<ValidatedResponse> {
        let mut params = Vec::new();
        if let Some(product_symbol) = product_symbol {
            params.push((
                "symbol".to_string(),
                self.exchange_symbol_for(product_symbol, super::client::BinanceMarket::Futures)?,
            ));
        }
        self.request(
            HttpMethod::Get,
            BinanceMarket::Futures,
            FUTURES_POSITION_INFO,
            params,
            true,
        )
        .await
    }

    pub(super) async fn order_request(
        &self,
        method: HttpMethod,
        product_symbol: &str,
        test: bool,
        side: &str,
        order_type: &str,
        extra_params: Vec<(String, String)>,
    ) -> Result<ValidatedResponse> {
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            if test {
                return Err(DcexError::InvalidInput(
                    "Binance does not provide a test-order endpoint for Equity orders.".to_string(),
                ));
            }
            return self
                .send_place_equity_order(product_symbol, side, order_type, extra_params)
                .await;
        }
        if market == BinanceMarket::Options && test {
            return Err(DcexError::InvalidInput(
                "Binance does not provide a test-order endpoint for Options orders.".to_string(),
            ));
        }
        let path = match (market, test) {
            (BinanceMarket::Spot, false) => SPOT_ORDER,
            (BinanceMarket::Spot, true) => SPOT_TEST_ORDER,
            (BinanceMarket::Futures, false) => FUTURES_ORDER,
            (BinanceMarket::Futures, true) => FUTURES_TEST_ORDER,
            (BinanceMarket::Options, false) => OPTIONS_ORDER,
            (BinanceMarket::Options, true) => unreachable!("handled above"),
            (BinanceMarket::PortfolioMargin, _) => unreachable!("explicit PM methods only"),
            (BinanceMarket::Equity, _) => unreachable!("handled above"),
            (BinanceMarket::CoinFutures, _) => {
                unreachable!("COIN-M uses its dedicated order methods")
            }
        };
        let mut params = vec![
            ("symbol".to_string(), self.exchange_symbol(product_symbol)?),
            ("side".to_string(), normalize_order_side(side)?),
            ("type".to_string(), order_type.to_string()),
        ];
        params.extend(extra_params);
        self.request(method, market, path, params, true).await
    }

    pub(super) async fn futures_algo_order_request(
        &self,
        method: HttpMethod,
        request: BinanceAlgoOrderLookupParams<'_>,
    ) -> Result<ValidatedResponse> {
        if request.algo_id.is_none() && request.client_algo_id.is_none() {
            return Err(DcexError::InvalidInput(
                "Either algoId or clientAlgoId is required.".to_string(),
            ));
        }
        let mut params = Vec::new();
        push_optional(&mut params, "algoId", request.algo_id);
        push_optional(&mut params, "clientAlgoId", request.client_algo_id);
        self.request(
            method,
            BinanceMarket::Futures,
            FUTURES_ALGO_ORDER,
            params,
            true,
        )
        .await
    }

    pub(super) async fn order_lookup_request(
        &self,
        method: HttpMethod,
        product_symbol: &str,
        request: BinanceOrderLookupParams<'_>,
    ) -> Result<ValidatedResponse> {
        if request.order_id.is_none() && request.orig_client_order_id.is_none() {
            return Err(DcexError::InvalidInput(
                "Either orderId or origClientOrderId is required.".to_string(),
            ));
        }
        let market = self.generic_market(product_symbol)?;
        if market == BinanceMarket::Equity {
            let order_id = request.order_id.ok_or_else(|| {
                DcexError::InvalidInput("Binance Equity order lookup requires orderId.".to_string())
            })?;
            if request.orig_client_order_id.is_some()
                || request.new_client_order_id.is_some()
                || request.cancel_restrictions.is_some()
            {
                return Err(DcexError::InvalidInput(
                    "Binance Equity order lookup supports orderId only.".to_string(),
                ));
            }
            let (method, path) = match method {
                HttpMethod::Get => (HttpMethod::Get, EQUITY_ORDER_DETAIL),
                HttpMethod::Delete => (HttpMethod::Post, EQUITY_ORDER_CANCEL),
                _ => {
                    return Err(DcexError::InvalidInput(
                        "unsupported Binance Equity order lookup method.".to_string(),
                    ));
                }
            };
            return self
                .request(
                    method,
                    BinanceMarket::Equity,
                    path,
                    vec![("orderId".to_string(), order_id.to_string())],
                    true,
                )
                .await;
        }
        if market == BinanceMarket::Options {
            // GET/DELETE /eapi/v1/order take symbol plus orderId or clientOrderId.
            if request.new_client_order_id.is_some() || request.cancel_restrictions.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance Options order lookup supports orderId or clientOrderId only."
                        .to_string(),
                ));
            }
            let mut params = vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)];
            push_optional(&mut params, "orderId", request.order_id);
            push_optional(&mut params, "clientOrderId", request.orig_client_order_id);
            return self
                .request(method, market, OPTIONS_ORDER, params, true)
                .await;
        }
        let path = if market == BinanceMarket::Spot {
            SPOT_ORDER
        } else {
            // USD-M DELETE/GET /fapi/v1/order take symbol plus orderId or origClientOrderId.
            if request.new_client_order_id.is_some() || request.cancel_restrictions.is_some() {
                return Err(DcexError::InvalidInput(
                    "Binance USD-M order lookup supports orderId or origClientOrderId only."
                        .to_string(),
                ));
            }
            FUTURES_ORDER
        };
        let mut params = vec![("symbol".to_string(), self.exchange_symbol(product_symbol)?)];
        push_optional(&mut params, "orderId", request.order_id);
        push_optional(
            &mut params,
            "origClientOrderId",
            request.orig_client_order_id,
        );
        if market == BinanceMarket::Spot {
            push_optional(&mut params, "newClientOrderId", request.new_client_order_id);
            push_optional(
                &mut params,
                "cancelRestrictions",
                request.cancel_restrictions,
            );
        }
        self.request(method, market, path, params, true).await
    }
}

/// Validates documented `timeInForce` values and futures-only flags before any request.
///
/// Spot: <https://developers.binance.com/docs/binance-spot-api-docs/enums> (GTC/IOC/FOK; no
/// reduceOnly/positionSide). USD-M: <https://developers.binance.com/docs/derivatives/usds-margined-futures/common-definition>
/// (GTC/IOC/FOK/GTX/GTD/RPI; reduceOnly "true"/"false"). Options:
/// <https://developers.binance.com/docs/derivatives/options-trading/trade/New-Order>.
/// `quoteNotionalLimit` and its order-list forms (`working…`, `pending…`, `pendingAbove…`,
/// `pendingBelow…`, `above…`, `below…`) cap the quote asset a Spot BUY order spends: a
/// positive decimal, on BUY legs only, and never with `quoteOrderQty` (Spot FAQ
/// "Using quoteNotionalLimit").
pub(super) fn validate_quote_notional_limits(params: &[(String, String)]) -> Result<()> {
    let get = |key: &str| {
        params
            .iter()
            .find(|(candidate, _)| candidate == key)
            .map(|(_, value)| value.as_str())
    };
    for (key, value) in params {
        let Some(prefix) = key
            .strip_suffix("QuoteNotionalLimit")
            .or_else(|| (key == "quoteNotionalLimit").then_some(""))
        else {
            continue;
        };
        if !crate::common::is_positive_plain_decimal(value) {
            return Err(super::params::invalid(format!(
                "{key} must be a positive decimal"
            )));
        }
        let side_key = match prefix {
            "" | "above" | "below" => "side",
            "working" => "workingSide",
            "pending" | "pendingAbove" | "pendingBelow" => "pendingSide",
            _ => {
                return Err(super::params::invalid(format!(
                    "unsupported Binance parameter: {key}"
                )));
            }
        };
        if !get(side_key).is_some_and(|side| side.eq_ignore_ascii_case("BUY")) {
            return Err(super::params::invalid(format!(
                "{key} applies to BUY orders only"
            )));
        }
        if prefix.is_empty() && get("quoteOrderQty").is_some() {
            return Err(super::params::invalid(
                "quoteNotionalLimit and quoteOrderQty cannot be combined",
            ));
        }
    }
    Ok(())
}

pub(super) fn validate_order_flags(
    market: BinanceMarket,
    params: &[(String, String)],
) -> Result<()> {
    let time_in_force: &[&str] = match market {
        BinanceMarket::Spot => &["GTC", "IOC", "FOK"],
        BinanceMarket::Futures => &["GTC", "IOC", "FOK", "GTX", "GTD", "RPI"],
        BinanceMarket::Options => &["GTC", "IOC", "FOK", "GTX"],
        _ => return Ok(()),
    };
    for (key, value) in params {
        match key.as_str() {
            "timeInForce" if !time_in_force.contains(&value.as_str()) => {
                return Err(DcexError::InvalidInput(format!(
                    "invalid Binance timeInForce: {value}; expected one of {}",
                    time_in_force.join(", ")
                )));
            }
            "reduceOnly" | "positionSide" if market == BinanceMarket::Spot => {
                return Err(DcexError::InvalidInput(format!(
                    "Binance Spot orders do not support {key}."
                )));
            }
            "reduceOnly" if !matches!(value.as_str(), "true" | "false") => {
                return Err(DcexError::InvalidInput(format!(
                    "invalid Binance reduceOnly: {value}; expected true or false"
                )));
            }
            _ => {}
        }
    }
    Ok(())
}

fn is_futures_conditional_order(order_type: &str) -> bool {
    matches!(
        order_type.to_ascii_uppercase().as_str(),
        "STOP" | "STOP_MARKET" | "TAKE_PROFIT" | "TAKE_PROFIT_MARKET" | "TRAILING_STOP_MARKET"
    )
}

fn futures_algo_params(params: Vec<(String, String)>) -> Vec<(String, String)> {
    params
        .into_iter()
        .map(|(key, value)| {
            let key = match key.as_str() {
                "stopPrice" => "triggerPrice".to_string(),
                "activationPrice" => "activatePrice".to_string(),
                "newClientOrderId" => "clientAlgoId".to_string(),
                _ => key,
            };
            (key, value)
        })
        .collect()
}

#[cfg(test)]
mod order_flag_tests {
    use super::*;

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect()
    }

    #[test]
    fn documented_time_in_force_and_reduce_only_are_accepted() {
        for tif in ["GTC", "IOC", "FOK"] {
            validate_order_flags(BinanceMarket::Spot, &pairs(&[("timeInForce", tif)]))
                .expect("spot tif");
        }
        for tif in ["GTC", "IOC", "FOK", "GTX", "GTD", "RPI"] {
            validate_order_flags(
                BinanceMarket::Futures,
                &pairs(&[("timeInForce", tif), ("reduceOnly", "true")]),
            )
            .expect("usd-m tif");
        }
        validate_order_flags(
            BinanceMarket::Futures,
            &pairs(&[("reduceOnly", "false"), ("positionSide", "LONG")]),
        )
        .expect("futures position side");
    }

    #[test]
    fn unsupported_flags_are_rejected() {
        for (market, params) in [
            (BinanceMarket::Spot, pairs(&[("timeInForce", "GTX")])),
            (BinanceMarket::Spot, pairs(&[("timeInForce", "gtc")])),
            (BinanceMarket::Spot, pairs(&[("reduceOnly", "true")])),
            (BinanceMarket::Spot, pairs(&[("positionSide", "LONG")])),
            (BinanceMarket::Futures, pairs(&[("timeInForce", "DAY")])),
            (BinanceMarket::Futures, pairs(&[("reduceOnly", "yes")])),
            (BinanceMarket::Futures, pairs(&[("reduceOnly", "1")])),
            (BinanceMarket::Options, pairs(&[("timeInForce", "GTD")])),
        ] {
            assert!(
                validate_order_flags(market, &params).is_err(),
                "{market:?} {params:?}"
            );
        }
    }
}
