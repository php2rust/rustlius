//! `UserReloaderListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener/UserReloaderListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\EventListener\UserReloaderListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\UserBundle\Reloader\UserReloaderInterface",
            r"Symfony\Component\EventDispatcher\GenericEvent",
        ])
        .property("private UserReloaderInterface $userReloader")
        .method(
            "__construct(UserReloaderInterface $userReloader)",
            constructor,
        )
        .method("reloadUser(GenericEvent $event): void", reload_user)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userReloader", args[0].clone())?;
    Ok(Value::Null)
}

/// `reloadUser()`.
fn reload_user(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\User\Model\UserInterface"),
    ])?;
    this.get("userReloader")?.call("reloadUser", &[&user])?;
    Ok(Value::Null)
}
