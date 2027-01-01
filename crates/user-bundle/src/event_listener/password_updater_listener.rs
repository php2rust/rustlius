//! `PasswordUpdaterListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener/PasswordUpdaterListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\EventListener\PasswordUpdaterListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Doctrine\Persistence\Event\LifecycleEventArgs",
            r"Sylius\Component\User\Model\UserInterface",
            r"Sylius\Component\User\Security\PasswordUpdaterInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private PasswordUpdaterInterface $passwordUpdater")
        .method(
            "__construct(PasswordUpdaterInterface $passwordUpdater)",
            constructor,
        )
        .method(
            "genericEventUpdater(GenericEvent $event): void",
            generic_event_updater,
        )
        .method("prePersist(LifecycleEventArgs $event): void", pre_persist)
        .method("preUpdate(LifecycleEventArgs $event): void", pre_update)
        .method(
            "protected updatePassword(UserInterface $user): void",
            update_password,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("passwordUpdater", args[0].clone())?;
    Ok(Value::Null)
}

/// `genericEventUpdater()`.
fn generic_event_updater(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    this.call("updatePassword", &[&event.call("getSubject", &[])?])?;
    Ok(Value::Null)
}

/// `prePersist()`.
fn pre_persist(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getObject", &[])?;
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::Null);
    }
    this.call("updatePassword", &[&user])?;
    Ok(Value::Null)
}

/// `preUpdate()`.
fn pre_update(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getObject", &[])?;
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Ok(Value::Null);
    }
    this.call("updatePassword", &[&user])?;
    Ok(Value::Null)
}

/// `updatePassword()`.
fn update_password(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.call("getPlainPassword", &[])?.is_null() {
        this.get("passwordUpdater")?
            .call("updatePassword", &[user])?;
    }
    Ok(Value::Null)
}
