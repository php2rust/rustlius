//! `RemoveShopUser`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/Command/Customer/RemoveShopUser.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\Command\Customer\RemoveShopUser";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .property("readonly mixed $shopUserId")
        .method("__construct(mixed $shopUserId)", constructor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserId", args[0].clone())?;
    Ok(Value::Null)
}
