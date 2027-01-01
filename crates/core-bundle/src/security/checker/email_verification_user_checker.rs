//! `EmailVerificationUserChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/Checker/EmailVerificationUserChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Security\Checker\EmailVerificationUserChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Security\Core\User\UserCheckerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private ChannelContextInterface $channelContext")
        .method(
            "__construct(ChannelContextInterface $channelContext)",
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
    this.set("channelContext", args[0].clone())?;
    Ok(Value::Null)
}

/// `checkPreAuth()`.
fn check_pre_auth(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::Null)
}

/// `checkPostAuth()`.
fn check_post_auth(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::Null);
    }
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    if !channel.is_a(r"Sylius\Component\Core\Model\ChannelInterface")
        || !channel
            .call("isAccountVerificationRequired", &[])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    if user.call("getVerifiedAt", &[])?.is_null() {
        let exception = construct(
            r"Symfony\Component\Security\Core\Exception\CustomUserMessageAccountStatusException",
            &[&Value::from("sylius.user.email_not_verified")],
        )?;
        exception.call("setUser", &[user])?;
        return Err(php::to_thrown(&exception));
    }
    Ok(Value::Null)
}
