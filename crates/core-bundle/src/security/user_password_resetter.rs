//! `UserPasswordResetter`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/UserPasswordResetter.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Security\UserPasswordResetter";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\CoreBundle\Security\UserPasswordResetterInterface"])
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Sylius\Component\User\Security\PasswordUpdaterInterface",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private PasswordUpdaterInterface $passwordUpdater")
        .property("private string $tokenTtl")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, PasswordUpdaterInterface \
                 $passwordUpdater, string $tokenTtl)",
            constructor,
        )
        .method("reset(string $token, string $password): void", reset)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userRepository", args[0].clone())?;
    this.set("passwordUpdater", args[1].clone())?;
    this.set("tokenTtl", args[2].clone())?;
    Ok(Value::Null)
}

/// `reset()`.
fn reset(this: &Value, args: &[Value]) -> Outcome {
    let token = &args[0];
    let password = &args[1];
    let user = this.get("userRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["passwordResetToken" => token.clone()],
        )],
    )?;
    if user.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\UserBundle\Exception\UserNotFoundException",
            &[&php::sprintf(&[
                &Value::from("No user found with reset token: %s"),
                token,
            ])?],
        )?);
    }
    let lifetime = construct("DateInterval", &[&this.get("tokenTtl")?])?;
    if !user
        .call("isPasswordRequestNonExpired", &[&lifetime])?
        .is_truthy()
    {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&Value::from("Password reset token has expired")],
        )?);
    }
    user.call("setPlainPassword", &[password])?;
    this.get("passwordUpdater")?
        .call("updatePassword", &[&user])?;
    user.call("setPasswordResetToken", &[&Value::Null])?;
    user.call("setPasswordRequestedAt", &[&Value::Null])?;
    Ok(Value::Null)
}
