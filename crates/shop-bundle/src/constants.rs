//! The constants of the classes and the interfaces, for templates and
//! expressions.
//!
//! Upstream: none

use php_class::constants::declare as constants;
use php_class::prelude::Value;

/// Declares the constants.
pub fn declare() {
    constants(
        r"Sylius\Bundle\ShopBundle\Grid\Account\OrderGridInterface",
        &[],
        &[("NAME", Value::from("sylius_shop_account_order"))],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Grid\ProductGridInterface",
        &[],
        &[("NAME", Value::from("sylius_shop_product"))],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Menu\AccountMenuBuilder",
        &[],
        &[("EVENT_NAME", Value::from("sylius.menu.shop.account"))],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Twig\Component\Cart\FormComponent",
        &[],
        &[
            (
                "SYLIUS_SHOP_CART_CHANGED",
                Value::from("sylius:shop:cart_changed"),
            ),
            (
                "SYLIUS_SHOP_CART_CLEARED",
                Value::from("sylius:shop:cart_cleared"),
            ),
        ],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Twig\Component\Checkout\Address\AddressBookComponent",
        &[],
        &[(
            "SYLIUS_SHOP_ADDRESS_UPDATED",
            Value::from("sylius:shop:address-updated"),
        )],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Twig\Component\ProductReview\ListComponent",
        &[],
        &[("DEFAULT_LIMIT", Value::Int(3))],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Twig\Component\Product\AddToCartFormComponent",
        &[],
        &[(
            "SYLIUS_SHOP_VARIANT_CHANGED",
            Value::from("sylius:shop:variant_changed"),
        )],
    );
    constants(
        r"Sylius\Bundle\ShopBundle\Twig\Component\Product\ListComponent",
        &[],
        &[("DEFAULT_LIMIT", Value::Int(8))],
    );
}
