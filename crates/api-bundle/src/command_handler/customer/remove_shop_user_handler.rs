//! `RemoveShopUserHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Customer/RemoveShopUserHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ApiBundle\CommandHandler\Customer\RemoveShopUserHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Customer\RemoveShopUser",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
        ])
        .property("private UserRepositoryInterface $shopUserRepository")
        .method(
            "__construct(UserRepositoryInterface $shopUserRepository)",
            constructor,
        )
        .method("__invoke(RemoveShopUser $removeShopUser): void", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("shopUserRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let remove_shop_user = &args[0];
    let shop_user = this
        .get("shopUserRepository")?
        .call("find", &[&remove_shop_user.get("shopUserId")?])?;
    if shop_user.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ApiBundle\Exception\UserNotFoundException",
            &[],
        )?);
    }
    shop_user.call("setCustomer", &[&Value::Null])?;
    this.get("shopUserRepository")?
        .call("remove", &[&shop_user])?;
    Ok(Value::Null)
}
