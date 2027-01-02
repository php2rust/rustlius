//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
#[expect(clippy::too_many_lines, reason = "one method of PHP")]
pub fn declare() {
    constants(
        r"Sylius\Component\Core\Model\AdjustmentInterface",
        &[],
        &[
            (
                "ORDER_ITEM_PROMOTION_ADJUSTMENT",
                Value::from("order_item_promotion"),
            ),
            ("ORDER_PROMOTION_ADJUSTMENT", Value::from("order_promotion")),
            (
                "ORDER_SHIPPING_PROMOTION_ADJUSTMENT",
                Value::from("order_shipping_promotion"),
            ),
            (
                "ORDER_UNIT_PROMOTION_ADJUSTMENT",
                Value::from("order_unit_promotion"),
            ),
            ("SHIPPING_ADJUSTMENT", Value::from("shipping")),
            ("TAX_ADJUSTMENT", Value::from("tax")),
        ],
    );
    constants(
        r"Sylius\Component\Core\Model\AdminUserInterface",
        &[r"Sylius\Component\User\Model\UserInterface"],
        &[
            (
                "DEFAULT_ADMIN_ROLE",
                Value::from("ROLE_ADMINISTRATION_ACCESS"),
            ),
            ("API_ACCESS_ROLE", Value::from("ROLE_API_ACCESS")),
        ],
    );
    constants(
        r"Sylius\Component\Core\Model\CustomerInterface",
        &[r"Sylius\Component\Customer\Model\CustomerInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\OrderInterface",
        &[r"Sylius\Component\Order\Model\OrderInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\PaymentInterface",
        &[r"Sylius\Component\Payment\Model\PaymentInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\ProductInterface",
        &[],
        &[
            ("VARIANT_SELECTION_CHOICE", Value::from("choice")),
            ("VARIANT_SELECTION_MATCH", Value::from("match")),
        ],
    );
    constants(
        r"Sylius\Component\Core\Model\ProductReviewInterface",
        &[r"Sylius\Component\Review\Model\ReviewInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\Scope",
        &[r"Sylius\Component\Addressing\Model\Scope"],
        &[
            ("SHIPPING", Value::from("shipping")),
            ("TAX", Value::from("tax")),
        ],
    );
    constants(
        r"Sylius\Component\Core\Model\ShipmentInterface",
        &[r"Sylius\Component\Shipping\Model\ShipmentInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\ShippingMethodInterface",
        &[r"Sylius\Component\Shipping\Model\ShippingMethodInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Model\ShopUserInterface",
        &[r"Sylius\Component\User\Model\UserInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\OrderCheckoutStates",
        &[],
        &[
            ("STATE_ADDRESSED", Value::from("addressed")),
            ("STATE_CART", Value::from("cart")),
            ("STATE_COMPLETED", Value::from("completed")),
            ("STATE_PAYMENT_SELECTED", Value::from("payment_selected")),
            ("STATE_PAYMENT_SKIPPED", Value::from("payment_skipped")),
            ("STATE_SHIPPING_SELECTED", Value::from("shipping_selected")),
            ("STATE_SHIPPING_SKIPPED", Value::from("shipping_skipped")),
        ],
    );
    constants(
        r"Sylius\Component\Core\OrderCheckoutTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_order_checkout")),
            ("TRANSITION_ADDRESS", Value::from("address")),
            ("TRANSITION_COMPLETE", Value::from("complete")),
            ("TRANSITION_SELECT_PAYMENT", Value::from("select_payment")),
            ("TRANSITION_SELECT_SHIPPING", Value::from("select_shipping")),
            ("TRANSITION_SKIP_PAYMENT", Value::from("skip_payment")),
            ("TRANSITION_SKIP_SHIPPING", Value::from("skip_shipping")),
        ],
    );
    constants(
        r"Sylius\Component\Core\OrderPaymentStates",
        &[],
        &[
            ("STATE_CART", Value::from("cart")),
            ("STATE_AWAITING_PAYMENT", Value::from("awaiting_payment")),
            (
                "STATE_PARTIALLY_AUTHORIZED",
                Value::from("partially_authorized"),
            ),
            ("STATE_AUTHORIZED", Value::from("authorized")),
            ("STATE_PARTIALLY_PAID", Value::from("partially_paid")),
            ("STATE_CANCELLED", Value::from("cancelled")),
            ("STATE_PAID", Value::from("paid")),
            (
                "STATE_PARTIALLY_REFUNDED",
                Value::from("partially_refunded"),
            ),
            ("STATE_REFUNDED", Value::from("refunded")),
        ],
    );
    constants(
        r"Sylius\Component\Core\OrderPaymentTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_order_payment")),
            ("TRANSITION_REQUEST_PAYMENT", Value::from("request_payment")),
            (
                "TRANSITION_PARTIALLY_AUTHORIZE",
                Value::from("partially_authorize"),
            ),
            ("TRANSITION_AUTHORIZE", Value::from("authorize")),
            ("TRANSITION_PARTIALLY_PAY", Value::from("partially_pay")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
            ("TRANSITION_PAY", Value::from("pay")),
            (
                "TRANSITION_PARTIALLY_REFUND",
                Value::from("partially_refund"),
            ),
            ("TRANSITION_REFUND", Value::from("refund")),
        ],
    );
    constants(
        r"Sylius\Component\Core\OrderShippingStates",
        &[],
        &[
            ("STATE_CART", Value::from("cart")),
            ("STATE_READY", Value::from("ready")),
            ("STATE_CANCELLED", Value::from("cancelled")),
            ("STATE_PARTIALLY_SHIPPED", Value::from("partially_shipped")),
            ("STATE_SHIPPED", Value::from("shipped")),
        ],
    );
    constants(
        r"Sylius\Component\Core\OrderShippingTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_order_shipping")),
            (
                "TRANSITION_REQUEST_SHIPPING",
                Value::from("request_shipping"),
            ),
            ("TRANSITION_PARTIALLY_SHIP", Value::from("partially_ship")),
            ("TRANSITION_SHIP", Value::from("ship")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
        ],
    );
    constants(
        r"Sylius\Component\Core\ProductReviewTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_product_review")),
            ("TRANSITION_ACCEPT", Value::from("accept")),
            ("TRANSITION_REJECT", Value::from("reject")),
        ],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Action\FixedDiscountPromotionActionCommand",
        &[],
        &[("TYPE", Value::from("order_fixed_discount"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Action\PercentageDiscountPromotionActionCommand",
        &[],
        &[("TYPE", Value::from("order_percentage_discount"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Action\ShippingPercentageDiscountPromotionActionCommand",
        &[],
        &[("TYPE", Value::from("shipping_percentage_discount"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Action\UnitFixedDiscountPromotionActionCommand",
        &[],
        &[("TYPE", Value::from("unit_fixed_discount"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Action\UnitPercentageDiscountPromotionActionCommand",
        &[],
        &[("TYPE", Value::from("unit_percentage_discount"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\CartQuantityRuleChecker",
        &[],
        &[("TYPE", Value::from("cart_quantity"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\ContainsProductRuleChecker",
        &[],
        &[("TYPE", Value::from("contains_product"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\CustomerGroupRuleChecker",
        &[],
        &[("TYPE", Value::from("customer_group"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\HasTaxonRuleChecker",
        &[],
        &[("TYPE", Value::from("has_taxon"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\ItemTotalRuleChecker",
        &[],
        &[("TYPE", Value::from("item_total"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\NthOrderRuleChecker",
        &[],
        &[("TYPE", Value::from("nth_order"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\ShippingCountryRuleChecker",
        &[],
        &[("TYPE", Value::from("shipping_country"))],
    );
    constants(
        r"Sylius\Component\Core\Promotion\Checker\Rule\TotalOfItemsFromTaxonRuleChecker",
        &[],
        &[("TYPE", Value::from("total_of_items_from_taxon"))],
    );
    constants(
        r"Sylius\Component\Core\Repository\AddressRepositoryInterface",
        &[r"Sylius\Component\Addressing\Repository\AddressRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\AvatarImageRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ChannelPricingLogEntryRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\CustomerRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\OrderItemRepositoryInterface",
        &[r"Sylius\Component\Order\Repository\OrderItemRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\OrderItemUnitRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\OrderRepositoryInterface",
        &[r"Sylius\Component\Order\Repository\OrderRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\PaymentMethodRepositoryInterface",
        &[r"Sylius\Component\Payment\Repository\PaymentMethodRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\PaymentRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ProductAssociationRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ProductRepositoryInterface",
        &[r"Sylius\Component\Product\Repository\ProductRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ProductReviewRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ProductTaxonRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ProductVariantRepositoryInterface",
        &[r"Sylius\Component\Product\Repository\ProductVariantRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\PromotionRepositoryInterface",
        &[r"Sylius\Component\Promotion\Repository\PromotionRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ShipmentRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ShippingCategoryRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Repository\ShippingMethodRepositoryInterface",
        &[r"Sylius\Component\Shipping\Repository\ShippingMethodRepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalGreaterThanOrEqualRuleChecker",
        &[],
        &[("TYPE", Value::from("order_total_greater_than_or_equal"))],
    );
    constants(
        r"Sylius\Component\Core\Shipping\Checker\Rule\OrderTotalLessThanOrEqualRuleChecker",
        &[],
        &[("TYPE", Value::from("order_total_less_than_or_equal"))],
    );
    constants(
        r"Sylius\Component\Core\SyliusLocaleEvents",
        &[],
        &[("CODE_CHANGED", Value::from("sylius.locale.code_changed"))],
    );
}
