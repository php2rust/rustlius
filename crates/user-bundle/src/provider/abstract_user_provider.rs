//! `AbstractUserProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Provider/AbstractUserProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Provider\AbstractUserProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .implements(&[
            r"Sylius\Bundle\UserBundle\Provider\UserProviderInterface",
            r"Symfony\Component\Security\Core\User\UserProviderInterface",
        ])
        .import(&[
            r"Sylius\Component\User\Canonicalizer\CanonicalizerInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("protected string $supportedUserClass")
        .property("protected UserRepositoryInterface $userRepository")
        .property("protected CanonicalizerInterface $canonicalizer")
        .method(
            "__construct(\
                 string $supportedUserClass, UserRepositoryInterface $userRepository, \
                 CanonicalizerInterface $canonicalizer)",
            constructor,
        )
        .method(
            "loadUserByUsername(mixed $username): UserInterface",
            load_user_by_username,
        )
        .method(
            "loadUserByIdentifier(string $identifier): UserInterface",
            load_user_by_identifier,
        )
        .method(
            "refreshUser(UserInterface $user): UserInterface",
            refresh_user,
        )
        .method("supportsClass(mixed $class): bool", supports_class)
        .method(
            "protected findUser(string $uniqueIdentifier): ?UserInterface",
            |_, _| {
                Err(php::abstract_method(
                    r"Sylius\Bundle\UserBundle\Provider\AbstractUserProvider",
                    "findUser",
                ))
            },
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("supportedUserClass", args[0].clone())?;
    this.set("userRepository", args[1].clone())?;
    this.set("canonicalizer", args[2].clone())?;
    Ok(Value::Null)
}

/// `loadUserByUsername()`.
fn load_user_by_username(this: &Value, args: &[Value]) -> Outcome {
    let mut username = args[0].clone();
    username = this
        .get("canonicalizer")?
        .call("canonicalize", &[&username])?;
    let user = this.call("findUser", &[&username])?;
    if user.is_null() {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\UserNotFoundException",
            &[&php::sprintf(&[
                &Value::from("Username \"%s\" does not exist."),
                &username,
            ])?],
        )?);
    }
    Ok(user)
}

/// `loadUserByIdentifier()`.
fn load_user_by_identifier(this: &Value, args: &[Value]) -> Outcome {
    let identifier = &args[0];
    this.call("loadUserByUsername", &[identifier])
}

/// `refreshUser()`.
fn refresh_user(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    if !user.is_a(r"Sylius\Component\User\Model\UserInterface") {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\UnsupportedUserException",
            &[&php::sprintf(&[
                &Value::from("User must implement \"%s\"."),
                &Value::from(r"Sylius\Component\User\Model\UserInterface"),
            ])?],
        )?);
    }
    if !this
        .call("supportsClass", &[&php::class_of(user)])?
        .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\UnsupportedUserException",
            &[&php::sprintf(&[
                &Value::from("Instances of \"%s\" are not supported."),
                &php::class_of(user),
            ])?],
        )?);
    }
    let reloaded_user = this
        .get("userRepository")?
        .call("find", &[&user.call("getId", &[])?])?;
    if reloaded_user.is_null() {
        return Err(php::exception(
            r"Symfony\Component\Security\Core\Exception\UserNotFoundException",
            &[&php::sprintf(&[
                &Value::from("User with ID \"%d\" could not be refreshed."),
                &user.call("getId", &[])?,
            ])?],
        )?);
    }
    Ok(reloaded_user)
}

/// `supportsClass()`.
fn supports_class(this: &Value, args: &[Value]) -> Outcome {
    let class = &args[0];
    Ok(Value::from(
        same(&this.get("supportedUserClass")?, class)
            || php::is_subclass_of(&[class, &this.get("supportedUserClass")?])?.is_truthy(),
    ))
}
