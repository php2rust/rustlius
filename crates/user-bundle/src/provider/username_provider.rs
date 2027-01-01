//! `UsernameProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Provider/UsernameProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Provider\UsernameProvider";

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
    let user = this.get("userRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["usernameCanonical" => unique_identifier.clone()],
        )],
    )?;
    assert::null_or_is_instance_of(&[
        &user,
        &Value::from(r"Symfony\Component\Security\Core\User\UserInterface"),
    ])?;
    Ok(user)
}
