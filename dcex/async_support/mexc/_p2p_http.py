"""MEXC P2P API endpoint mixin."""

from typing import Any

from ._http_manager import HTTPManager


class P2PHTTP(HTTPManager):
    """MEXC P2P API: ads, orders, chat and the fiat wallet."""

    async def get_p2p_my_ads(
        self,
        *,
        adv_no: str | None = None,
        merchant_id: str | None = None,
        coin_id: str | None = None,
        fiat_unit: str | None = None,
        side: str | None = None,
        adv_status: str | None = None,
        kyc_level: str | None = None,
        support_kyc_country: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        page: int | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/merchant/ads/pagination.

        ``adv_status`` takes comma-separated ad statuses; ``limit`` is at most 10.
        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-my-ads-pagination
        """
        return await self._native_private(
            "get_p2p_my_ads",
            self._native_params(
                **{
                    "advNo": adv_no,
                    "merchantId": merchant_id,
                    "coinId": coin_id,
                    "fiatUnit": fiat_unit,
                    "side": side,
                    "advStatus": adv_status,
                    "kycLevel": kyc_level,
                    "supportKycCountry": support_kyc_country,
                    "startTime": start_time,
                    "endTime": end_time,
                    "page": page,
                    "limit": limit,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_ads(
        self,
        *,
        fiat_unit: str,
        country_code: str | None = None,
        side: str | None = None,
        amount: str | None = None,
        quantity: str | None = None,
        coin_id: str,
        pay_method: str | None = None,
        allow_trade: bool | None = None,
        have_trade: bool | None = None,
        follow: bool | None = None,
        page: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/market/ads/pagination.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-market-ads-pagination
        """
        return await self._native_private(
            "get_p2p_ads",
            self._native_params(
                **{
                    "fiatUnit": fiat_unit,
                    "countryCode": country_code,
                    "side": side,
                    "amount": amount,
                    "quantity": quantity,
                    "coinId": coin_id,
                    "payMethod": pay_method,
                    "allowTrade": allow_trade,
                    "haveTrade": have_trade,
                    "follow": follow,
                    "page": page,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_maker_orders(
        self,
        *,
        coin_id: str | None = None,
        adv_order_no: str | None = None,
        side: str | None = None,
        order_deal_state: str | None = None,
        start_time: int,
        end_time: int,
        last_create_time: int | None = None,
        last_id: str | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/merchant/order/paginationV2.

        ``order_deal_state`` takes comma-separated order states. Pages after the first pass
        the previous page's last ``createTime`` and ``advOrderNo`` as ``last_create_time``
        and ``last_id``.
        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-merchant-order-pagination-v2
        """
        return await self._native_private(
            "get_p2p_maker_orders",
            self._native_params(
                **{
                    "coinId": coin_id,
                    "advOrderNo": adv_order_no,
                    "side": side,
                    "orderDealState": order_deal_state,
                    "startTime": start_time,
                    "endTime": end_time,
                    "lastCreateTime": last_create_time,
                    "lastId": last_id,
                    "limit": limit,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_orders(
        self,
        *,
        coin_id: str | None = None,
        adv_order_no: str | None = None,
        side: str | None = None,
        order_deal_state: str | None = None,
        start_time: int | None = None,
        end_time: int | None = None,
        last_create_time: int | None = None,
        last_id: str | None = None,
        limit: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/market/order/paginationV2.

        Pages after the first pass the previous page's last ``createTime`` and
        ``advOrderNo`` as ``last_create_time`` and ``last_id``.
        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-market-order-pagination-v2
        """
        return await self._native_private(
            "get_p2p_orders",
            self._native_params(
                **{
                    "coinId": coin_id,
                    "advOrderNo": adv_order_no,
                    "side": side,
                    "orderDealState": order_deal_state,
                    "startTime": start_time,
                    "endTime": end_time,
                    "lastCreateTime": last_create_time,
                    "lastId": last_id,
                    "limit": limit,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_order_detail(
        self,
        *,
        adv_order_no: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/order/detail.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-order-detail
        """
        return await self._native_private(
            "get_p2p_order_detail",
            self._native_params(
                **{
                    "advOrderNo": adv_order_no,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_payment_methods(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/merchant/payment/methods.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-account-payment-methods
        """
        return await self._native_private(
            "get_p2p_payment_methods",
            self._native_params(
                **{
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_reference_price(
        self,
        *,
        coin_id: str,
        fiat_unit: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/market/reference_price.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-reference-price
        """
        return await self._native_private(
            "get_p2p_reference_price",
            self._native_params(
                **{
                    "coinId": coin_id,
                    "fiatUnit": fiat_unit,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_ad_limits(
        self,
        *,
        coin_id: str,
        fiat_unit: str,
        side: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/merchant/ads/limit.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-ads-limit
        """
        return await self._native_private(
            "get_p2p_ad_limits",
            self._native_params(
                **{
                    "coinId": coin_id,
                    "fiatUnit": fiat_unit,
                    "side": side,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_fiat_balance(
        self,
        *,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/merchant/asset.

        Source: https://www.mexc.com/api-docs/p2p/account-order-info/get-fiat-wallet-asset
        """
        return await self._native_private(
            "get_p2p_fiat_balance",
            self._native_params(
                **{
                    "recvWindow": recv_window,
                }
            ),
        )

    async def create_p2p_order(
        self,
        *,
        adv_no: str,
        amount: str | None = None,
        tradable_quantity: str | None = None,
        user_confirm_payment_id: int | None = None,
        user_confirm_pay_method_id: int | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/order/deal.

        Places an order against a market ad; it executes on submit. Pass ``amount`` to
        buy or ``tradable_quantity`` to sell; selling needs ``user_confirm_payment_id``
        and buying ``user_confirm_pay_method_id``.
        Source: https://www.mexc.com/api-docs/p2p/order-management/create-order
        """
        return await self._native_private(
            "create_p2p_order",
            self._native_params(
                **{
                    "advNo": adv_no,
                    "amount": amount,
                    "tradableQuantity": tradable_quantity,
                    "userConfirmPaymentId": user_confirm_payment_id,
                    "userConfirmPayMethodId": user_confirm_pay_method_id,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def mark_p2p_order_paid(
        self,
        *,
        adv_order_no: str,
        user_confirm_payment_id: int,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/confirm_paid.

        Source: https://www.mexc.com/api-docs/p2p/order-management/confirm-paid
        """
        return await self._native_private(
            "mark_p2p_order_paid",
            self._native_params(
                **{
                    "advOrderNo": adv_order_no,
                    "userConfirmPaymentId": user_confirm_payment_id,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def release_p2p_order_assets(
        self,
        *,
        adv_order_no: str,
        notify_type: str | None = None,
        notify_code: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/release_coin.

        The seller releases the crypto to the buyer and completes the order; it executes
        on submit with no second confirmation.
        Source: https://www.mexc.com/api-docs/p2p/order-management/release-coin
        """
        return await self._native_private(
            "release_p2p_order_assets",
            self._native_params(
                **{
                    "advOrderNo": adv_order_no,
                    "notifyType": notify_type,
                    "notifyCode": notify_code,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def cancel_p2p_order(
        self,
        *,
        adv_order_no: str,
        cancel_type: str | int,
        cancel_remark: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/customer/order/cancel.

        Only buyers cancel, and only NOT_PAID or PAID orders. ``cancel_type`` takes a
        CancelType name or number.
        Source: https://www.mexc.com/api-docs/p2p/order-management/cancel-order
        """
        return await self._native_private(
            "cancel_p2p_order",
            self._native_params(
                **{
                    "advOrderNo": adv_order_no,
                    "cancelType": cancel_type,
                    "cancelRemark": cancel_remark,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def reject_p2p_order_verification(
        self,
        *,
        adv_order_no: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/over/verify/fail.

        Rejects the buyer's additional verification and cancels the order.
        Source: https://www.mexc.com/api-docs/p2p/order-management/reject-additional-verification
        """
        return await self._native_private(
            "reject_p2p_order_verification",
            self._native_params(
                **{
                    "advOrderNo": adv_order_no,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def save_p2p_ad(
        self,
        *,
        adv_no: str | None = None,
        pay_time_limit: int,
        init_quantity: str | None = None,
        supply_quantity: str | None = None,
        reduce_quantity: str | None = None,
        price: str,
        coin_id: str,
        country_code: str | None = None,
        side: str,
        adv_status: str | None = None,
        fiat_unit: str,
        pay_method: str | None = None,
        auto_reply_msg: str | None = None,
        trade_terms: str | None = None,
        min_single_trans_amount: str,
        max_single_trans_amount: str,
        kyc_level: str | None = None,
        user_all_trade_count_min: int,
        user_all_trade_count_max: int,
        max_pay_limit: int | None = None,
        buyer_reg_days_limit: int | None = None,
        price_type: int | None = None,
        price_ratio: str | None = None,
        over_verify: str | dict[str, Any] | None = None,
        support_kyc_country: str | None = None,
        merchant_trade_enable: bool | None = None,
        only_trade_kyb_user: bool | None = None,
        paymethod_ids: str | None = None,
        display: int | None = None,
        ads_type: int | None = None,
        ad_display_area_type: int | None = None,
        security_order_paymethod_ids: str | None = None,
        security_order_payment_info: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/ads/save_or_update.

        Creates an ad, or updates the ad named by ``adv_no``. SELL ads take receiving
        account IDs in ``pay_method``, BUY ads payment method type IDs in
        ``paymethod_ids``. ``over_verify`` (SELL ads) is a JSON object such as
        ``{"types": [1, 3]}``, given as a dict or a JSON string.
        Source: https://www.mexc.com/api-docs/p2p/advertisement-management/save-or-update-ad
        """
        return await self._native_private(
            "save_p2p_ad",
            self._native_params(
                **{
                    "advNo": adv_no,
                    "payTimeLimit": pay_time_limit,
                    "initQuantity": init_quantity,
                    "supplyQuantity": supply_quantity,
                    "reduceQuantity": reduce_quantity,
                    "price": price,
                    "coinId": coin_id,
                    "countryCode": country_code,
                    "side": side,
                    "advStatus": adv_status,
                    "fiatUnit": fiat_unit,
                    "payMethod": pay_method,
                    "autoReplyMsg": auto_reply_msg,
                    "tradeTerms": trade_terms,
                    "minSingleTransAmount": min_single_trans_amount,
                    "maxSingleTransAmount": max_single_trans_amount,
                    "kycLevel": kyc_level,
                    "userAllTradeCountMin": user_all_trade_count_min,
                    "userAllTradeCountMax": user_all_trade_count_max,
                    "maxPayLimit": max_pay_limit,
                    "buyerRegDaysLimit": buyer_reg_days_limit,
                    "priceType": price_type,
                    "priceRatio": price_ratio,
                    "overVerify": over_verify,
                    "supportKycCountry": support_kyc_country,
                    "merchantTradeEnable": merchant_trade_enable,
                    "onlyTradeKybUser": only_trade_kyb_user,
                    "paymethodIds": paymethod_ids,
                    "display": display,
                    "adsType": ads_type,
                    "adDisplayAreaType": ad_display_area_type,
                    "securityOrderPaymethodIds": security_order_paymethod_ids,
                    "securityOrderPaymentInfo": security_order_payment_info,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def switch_p2p_merchant_service(
        self,
        *,
        open: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/service/switch.

        ``open=False`` takes all ads offline; ``open=True`` relists the ads it delisted.
        Source: https://www.mexc.com/api-docs/p2p/advertisement-management/merchant-service-switch
        """
        return await self._native_private(
            "switch_p2p_merchant_service",
            self._native_params(
                **{
                    "open": open,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def adjust_p2p_ad_quantity(
        self,
        *,
        adv_no: str,
        target_quantity: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/ads/quantity/adjust.

        Sets the ad's available quantity to ``target_quantity``.
        Source: https://www.mexc.com/api-docs/p2p/advertisement-management/adjust-ad-quantity
        """
        return await self._native_private(
            "adjust_p2p_ad_quantity",
            self._native_params(
                **{
                    "advNo": adv_no,
                    "targetQuantity": target_quantity,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def set_p2p_ad_state(
        self,
        *,
        adv_no: str,
        open: bool,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        POST /api/v3/fiat/merchant/ads/state.

        Source: https://www.mexc.com/api-docs/p2p/advertisement-management/toggle-ad-state
        """
        return await self._native_private(
            "set_p2p_ad_state",
            self._native_params(
                **{
                    "advNo": adv_no,
                    "open": open,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_chat_conversation(
        self,
        *,
        order_no: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/retrieveChatConversation.

        Source: https://www.mexc.com/api-docs/p2p/chat/retrieve-chat-conversation
        """
        return await self._native_private(
            "get_p2p_chat_conversation",
            self._native_params(
                **{
                    "orderNo": order_no,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_chat_messages(
        self,
        *,
        conversation_id: int,
        page: int,
        limit: int,
        chat_message_type: str | None = None,
        id: int | None = None,
        sort: str | None = None,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/retrieveChatMessageWithPagination.

        ``limit`` is 1 to 50.
        Source: https://www.mexc.com/api-docs/p2p/chat/retrieve-chat-message-with-pagination
        """
        return await self._native_private(
            "get_p2p_chat_messages",
            self._native_params(
                **{
                    "conversationId": conversation_id,
                    "page": page,
                    "limit": limit,
                    "chatMessageType": chat_message_type,
                    "id": id,
                    "sort": sort,
                    "recvWindow": recv_window,
                }
            ),
        )

    async def get_p2p_chat_file_url(
        self,
        *,
        file_id: str,
        recv_window: int | None = None,
    ) -> Any:  # noqa: ANN401
        """
        GET /api/v3/fiat/downloadFile.

        Returns the download URL of a chat file.
        Source: https://www.mexc.com/api-docs/p2p/chat/download-file
        """
        return await self._native_private(
            "get_p2p_chat_file_url",
            self._native_params(
                **{
                    "fileId": file_id,
                    "recvWindow": recv_window,
                }
            ),
        )
