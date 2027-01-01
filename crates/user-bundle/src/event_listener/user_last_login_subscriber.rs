//! `UserLastLoginSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener/UserLastLoginSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\EventListener\UserLastLoginSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            "DateInterval",
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Bundle\UserBundle\Event\UserEvent",
            r"Symfony\Component\Security\Http\Event\InteractiveLoginEvent",
        ])
        .property("private ?DateInterval $trackInterval")
        .property("private readonly ObjectManager $userManager")
        .property("private readonly string $userClass")
        .method(
            "__construct(ObjectManager $userManager, string $userClass, ?string $trackInterval)",
            constructor,
        )
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method(
            "onSecurityInteractiveLogin(InteractiveLoginEvent $event): void",
            on_security_interactive_login,
        )
        .method("onImplicitLogin(UserEvent $event): void", on_implicit_login)
        .method(
            "private updateUserLastLogin(mixed $user): void",
            update_user_last_login,
        )
        .method(
            "private shouldUserBeUpdated(mixed $user): bool",
            should_user_be_updated,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userManager", args[0].clone())?;
    this.set("userClass", args[1].clone())?;
    let track_interval = &args[2];
    this.set(
        "trackInterval",
        if track_interval.is_null() {
            Value::Null
        } else {
            construct("DateInterval", &[track_interval])?
        },
    )?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array!["security.interactive_login" => "onSecurityInteractiveLogin", "sylius.user.security.implicit_login" => "onImplicitLogin"],
    ))
}

/// `onSecurityInteractiveLogin()`.
fn on_security_interactive_login(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call(
        "updateUserLastLogin",
        &[&event
            .call("getAuthenticationToken", &[])?
            .call("getUser", &[])?],
    )?;
    Ok(Value::Null)
}

/// `onImplicitLogin()`.
fn on_implicit_login(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call("updateUserLastLogin", &[&event.call("getUser", &[])?])?;
    Ok(Value::Null)
}

/// `updateUserLastLogin()`.
fn update_user_last_login(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !this.call("shouldUserBeUpdated", &[user])?.is_truthy() {
        return Ok(Value::Null);
    }
    user.call("setLastLogin", &[&construct("DateTime", &[])?])?;
    this.get("userManager")?.call("persist", &[user])?;
    this.get("userManager")?.call("flush", &[])?;
    Ok(Value::Null)
}

/// `shouldUserBeUpdated()`.
fn should_user_be_updated(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.is_a(&this.get("userClass")?.text()?) {
        return Ok(Value::from(false));
    }
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Err(php::exception(
            "UnexpectedValueException",
            &[&Value::from(
                "In order to use this subscriber, your class has to implement UserInterface",
            )],
        )?);
    }
    let last_login_date = user.call("getLastLogin", &[])?;
    if this.get("trackInterval")?.is_null() || last_login_date.is_null() {
        return Ok(Value::from(true));
    }
    Ok(Value::from(!ops::less(
        &construct("DateTime", &[])?.call("sub", &[&this.get("trackInterval")?])?,
        &last_login_date,
    )))
}
