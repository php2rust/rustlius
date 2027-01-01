//! `EnabledUserChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Component/User/Security/Checker/EnabledUserChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Component\User\Security\Checker\EnabledUserChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Security\Core\User\UserCheckerInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
            r"Symfony\Contracts\Translation\TranslatorInterface",
        ])
        .property("private ?TranslatorInterface $translator")
        .method(
            "__construct(?TranslatorInterface $translator = null)",
            constructor,
        )
        .method("checkPreAuth(UserInterface $user): void", check_pre_auth)
        .method(
            "checkPostAuth(UserInterface $user, ?TokenInterface $token = null): void",
            check_post_auth,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("translator", args[0].clone())?;
    if this.get("translator")?.is_null() {
        php::trigger_deprecation(&[
            &Value::from("sylius/user"),
            &Value::from("2.3"),
            &Value::from(
                "Not passing a \"%s\" to \"%s\" is deprecated and will be required in Sylius \
                 3.0.",
            ),
            &Value::from(r"Symfony\Contracts\Translation\TranslatorInterface"),
            &Value::from(r"Sylius\Component\User\Security\Checker\EnabledUserChecker"),
        ])?;
    }
    Ok(Value::Null)
}

/// `checkPreAuth()`.
fn check_pre_auth(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::Null);
    }
    if !user.call("isEnabled", &[])?.is_truthy() {
        let exception = if this.get("translator")?.is_null() {
            construct(
                r"Symfony\Component\Security\Core\Exception\DisabledException",
                &[&Value::from("User account is disabled.")],
            )?
        } else {
            construct(
                r"Symfony\Component\Security\Core\Exception\CustomUserMessageAccountStatusException",
                &[&this.get("translator")?.call(
                    "trans",
                    &[
                        &Value::from("sylius.user.account_disabled"),
                        &Value::from(PhpArray::new()),
                        &Value::from("validators"),
                    ],
                )?],
            )?
        };
        exception.call("setUser", &[user])?;
        return Err(php::to_thrown(&exception));
    }
    Ok(Value::Null)
}

/// `checkPostAuth()`.
fn check_post_auth(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}
