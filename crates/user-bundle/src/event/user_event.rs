//! `UserEvent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Event/UserEvent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Event\UserEvent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Contracts\EventDispatcher\Event")
        .import(&[r"Sylius\Component\User\Model\UserInterface"])
        .property("private UserInterface $user")
        .method("__construct(UserInterface $user)", constructor)
        .getter("getUser(): UserInterface", "user")
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("user", args[0].clone())?;
    Ok(Value::Null)
}
