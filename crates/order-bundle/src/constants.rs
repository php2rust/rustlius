//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\OrderBundle\Attribute\AsCartContext",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.context.cart"))],
    );
    constants(
        r"Sylius\Bundle\OrderBundle\Attribute\AsOrderProcessor",
        &[],
        &[("SERVICE_TAG", Value::from("sylius.order_processor"))],
    );
    constants(
        r"Sylius\Bundle\OrderBundle\DependencyInjection\Compiler\RegisterCartContextsPass",
        &[],
        &[(
            "CART_CONTEXT_SERVICE_TAG",
            Value::from("sylius.context.cart"),
        )],
    );
    constants(
        r"Sylius\Bundle\OrderBundle\DependencyInjection\Compiler\RegisterProcessorsPass",
        &[],
        &[(
            "PROCESSOR_SERVICE_TAG",
            Value::from("sylius.order_processor"),
        )],
    );
    constants(
        r"Sylius\Bundle\OrderBundle\SyliusExpiredCartsEvents",
        &[],
        &[
            ("PRE_REMOVE", Value::from("sylius.carts.pre_remove")),
            ("POST_REMOVE", Value::from("sylius.carts.post_remove")),
        ],
    );
}
