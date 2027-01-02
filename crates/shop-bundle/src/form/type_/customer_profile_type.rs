//! `CustomerProfileType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/CustomerProfileType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\CustomerProfileType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .method("getBlockPrefix(): string", get_block_prefix)
        .method("getParent(): string", get_parent)
        .register();
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_shop_customer_profile".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CustomerBundle\Form\Type\CustomerProfileType".into())
}
