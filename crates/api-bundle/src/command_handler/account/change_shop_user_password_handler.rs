//! `ChangeShopUserPasswordHandler`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ApiBundle/CommandHandler/Account/ChangeShopUserPasswordHandler.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ApiBundle\CommandHandler\Account\ChangeShopUserPasswordHandler";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\ApiBundle\Command\Account\ChangeShopUserPassword",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\PasswordUpdaterInterface",
        ])
        .property("private PasswordUpdaterInterface $passwordUpdater")
        .property("private UserRepositoryInterface $userRepository")
        .method(
            "__construct(\
                 PasswordUpdaterInterface $passwordUpdater, UserRepositoryInterface \
                 $userRepository)",
            constructor,
        )
        .method(
            "__invoke(ChangeShopUserPassword $changeShopUserPassword): void",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("passwordUpdater", args[0].clone())?;
    this.set("userRepository", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let change_shop_user_password = &args[0];
    if !same(
        &change_shop_user_password.get("confirmNewPassword")?,
        &change_shop_user_password.get("newPassword")?,
    ) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Passwords do not match.")],
        )?);
    }
    let user = this
        .get("userRepository")?
        .call("find", &[&change_shop_user_password.get("shopUserId")?])?;
    assert::not_null(&[&user])?;
    user.call(
        "setPlainPassword",
        &[&change_shop_user_password.get("newPassword")?],
    )?;
    this.get("passwordUpdater")?
        .call("updatePassword", &[&user])?;
    Ok(Value::Null)
}
