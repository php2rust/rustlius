//! `OrderType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/OrderBundle/Form/Type/OrderType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\OrderBundle\Form\Type\OrderType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .method("getBlockPrefix(): string", get_block_prefix)
        .register();
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_order".into())
}
