//! `CustomerDefaultAddressType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Form/Type/CustomerDefaultAddressType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ShopBundle\Form\Type\CustomerDefaultAddressType";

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
    Ok("sylius_shop_customer_default_address".into())
}

/// `getParent()`.
fn get_parent(_: &Value, _: &[Value]) -> Outcome {
    Ok(r"Sylius\Bundle\CoreBundle\Form\Type\Customer\CustomerDefaultAddressType".into())
}
