//! `EmailProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Provider/EmailProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Provider\EmailProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UserBundle\Provider\AbstractUserProvider")
        .import(&[r"Symfony\Component\Security\Core\User\UserInterface"])
        .method(
            "protected findUser(string $uniqueIdentifier): ?UserInterface",
            find_user,
        )
        .register();
}

/// `findUser()`.
fn find_user(this: &Value, args: &[Value]) -> Outcome {
    let unique_identifier = &args[0];
    this.get("userRepository")?
        .call("findOneByEmail", &[unique_identifier])
}
