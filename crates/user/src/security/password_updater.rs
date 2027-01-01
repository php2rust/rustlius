//! `PasswordUpdater`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/PasswordUpdater.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Security\PasswordUpdater";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Component\User\Security\PasswordUpdaterInterface"])
        .import(&[
            r"Sylius\Component\User\Model\CredentialsHolderInterface",
            r"Symfony\Component\PasswordHasher\Hasher\UserPasswordHasherInterface",
        ])
        .property("private UserPasswordHasherInterface $userPasswordHasher")
        .method(
            "__construct(UserPasswordHasherInterface $userPasswordHasher)",
            constructor,
        )
        .method(
            "updatePassword(CredentialsHolderInterface $user): void",
            update_password,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userPasswordHasher", args[0].clone())?;
    Ok(Value::Null)
}

/// `updatePassword()`.
fn update_password(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if php::in_array(&[
        &user.call("getPlainPassword", &[])?,
        &Value::from(php_array!["", Value::Null]),
        &Value::from(true),
    ])?
    .is_truthy()
    {
        return Ok(Value::Null);
    }
    user.call(
        "setPassword",
        &[&this.get("userPasswordHasher")?.call(
            "hashPassword",
            &[user, &user.call("getPlainPassword", &[])?],
        )?],
    )?;
    user.call("eraseCredentials", &[])?;
    Ok(Value::Null)
}
