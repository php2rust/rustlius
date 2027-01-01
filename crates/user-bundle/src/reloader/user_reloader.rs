//! `UserReloader`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Reloader/UserReloader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Reloader\UserReloader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\UserBundle\Reloader\UserReloaderInterface"])
        .import(&[
            r"Doctrine\Persistence\ObjectManager",
            r"Sylius\Component\User\Model\UserInterface",
        ])
        .property("private ObjectManager $objectManager")
        .method("__construct(ObjectManager $objectManager)", constructor)
        .method("reloadUser(UserInterface $user): void", reload_user)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("objectManager", args[0].clone())?;
    Ok(Value::Null)
}

/// `reloadUser()`.
fn reload_user(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    this.get("objectManager")?.call("refresh", &[user])?;
    Ok(Value::Null)
}
