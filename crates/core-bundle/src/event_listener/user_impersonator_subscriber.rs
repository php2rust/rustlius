//! `UserImpersonatorSubscriber`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/EventListener/UserImpersonatorSubscriber.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\EventListener\UserImpersonatorSubscriber";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\Component\EventDispatcher\EventSubscriberInterface"])
        .import(&[
            r"Symfony\Bundle\SecurityBundle\Security\FirewallMap",
            r"Symfony\Component\Security\Http\Event\LogoutEvent",
        ])
        .property("private FirewallMap $firewallMap")
        .method("__construct(FirewallMap $firewallMap)", constructor)
        .method("static getSubscribedEvents(): array", get_subscribed_events)
        .method("unimpersonate(LogoutEvent $event): void", unimpersonate)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("firewallMap", args[0].clone())?;
    Ok(Value::Null)
}

/// `getSubscribedEvents()`.
fn get_subscribed_events(_: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        php_array![r"Symfony\Component\Security\Http\Event\LogoutEvent" => "unimpersonate"],
    ))
}

/// `unimpersonate()`.
fn unimpersonate(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let request = event.call("getRequest", &[])?;
    let config = this
        .get("firewallMap")?
        .call("getFirewallConfig", &[&request])?;
    if !config.is_truthy() {
        return Ok(Value::Null);
    }
    match php::attempt(|| {
        request.call("getSession", &[])?.call(
            "remove",
            &[&php::sprintf(&[
                &Value::from("_security_impersonate_sylius_%s"),
                &config.call("getName", &[])?,
            ])?],
        )?;
        Ok(())
    }) {
        Ok(()) => {}
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
            ) => {}
        Err(thrown) => return Err(thrown),
    }
    Ok(Value::Null)
}
