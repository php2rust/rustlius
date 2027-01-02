//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Component\Order\Model\OrderInterface",
        &[],
        &[
            ("STATE_CART", Value::from("cart")),
            ("STATE_NEW", Value::from("new")),
            ("STATE_CANCELLED", Value::from("cancelled")),
            ("STATE_FULFILLED", Value::from("fulfilled")),
        ],
    );
    constants(
        r"Sylius\Component\Order\Repository\OrderItemRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Order\Repository\OrderRepositoryInterface",
        &[r"Sylius\Resource\Doctrine\Persistence\RepositoryInterface"],
        &[],
    );
    constants(
        r"Sylius\Component\Order\OrderTransitions",
        &[],
        &[
            ("GRAPH", Value::from("sylius_order")),
            ("TRANSITION_CREATE", Value::from("create")),
            ("TRANSITION_CANCEL", Value::from("cancel")),
            ("TRANSITION_FULFILL", Value::from("fulfill")),
        ],
    );
    constants(
        r"Sylius\Component\Order\SyliusCartEvents",
        &[],
        &[
            ("CART_CHANGE", Value::from("sylius.cart_change")),
            ("CART_POST_CHANGE", Value::from("sylius.cart_post_change")),
            ("CART_CLEAR", Value::from("sylius.cart_clear")),
            ("CART_POST_CLEAR", Value::from("sylius.cart_post_clear")),
            ("CART_ITEM_ADD", Value::from("sylius.cart_item_add")),
            (
                "CART_ITEM_POST_ADD",
                Value::from("sylius.cart_item_post_add"),
            ),
            ("CART_ITEM_REMOVE", Value::from("sylius.cart_item_remove")),
            (
                "CART_ITEM_POST_REMOVE",
                Value::from("sylius.cart_item_post_remove"),
            ),
            ("CART_SUMMARY", Value::from("sylius.cart_summary")),
        ],
    );
}
