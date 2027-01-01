//! `VerificationAwareEnabledUserChecker`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Security/Checker/VerificationAwareEnabledUserChecker.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\CoreBundle\Security\Checker\VerificationAwareEnabledUserChecker";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\Security\Core\User\UserCheckerInterface"])
        .import(&[
            r"Sylius\Component\Channel\Context\ChannelContextInterface",
            r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface",
            r"Symfony\Component\Security\Core\User\UserCheckerInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private UserCheckerInterface $userChecker")
        .property("private ChannelContextInterface $channelContext")
        .method(
            "__construct(\
                 UserCheckerInterface $userChecker, ChannelContextInterface $channelContext)",
            constructor,
        )
        .method("checkPreAuth(UserInterface $user): void", check_pre_auth)
        .method(
            "checkPostAuth(UserInterface $user, ?TokenInterface $token = null): void",
            check_post_auth,
        )
        .method(
            "private isPendingVerification(UserInterface $user): bool",
            is_pending_verification,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userChecker", args[0].clone())?;
    this.set("channelContext", args[1].clone())?;
    Ok(Value::Null)
}

/// `checkPreAuth()`.
fn check_pre_auth(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if this.call("isPendingVerification", &[user])?.is_truthy() {
        return Ok(Value::Null);
    }
    this.get("userChecker")?.call("checkPreAuth", &[user])?;
    Ok(Value::Null)
}

/// `checkPostAuth()`.
fn check_post_auth(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    this.get("userChecker")?.call("checkPostAuth", &[user])?;
    Ok(Value::Null)
}

/// `isPendingVerification()`.
fn is_pending_verification(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::from(false));
    }
    let channel = this.get("channelContext")?.call("getChannel", &[])?;
    Ok(Value::from(
        channel.is_a(r"Sylius\Component\Core\Model\ChannelInterface")
            && channel
                .call("isAccountVerificationRequired", &[])?
                .is_truthy()
            && user.call("getVerifiedAt", &[])?.is_null(),
    ))
}
