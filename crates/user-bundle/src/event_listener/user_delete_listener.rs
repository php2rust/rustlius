//! `UserDeleteListener`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/EventListener/UserDeleteListener.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\EventListener\UserDeleteListener";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\User\Model\UserInterface",
            r"Sylius\Resource\Symfony\EventDispatcher\GenericEvent",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private TokenStorageInterface $tokenStorage")
        .property("private RequestStack $requestStack")
        .method(
            "__construct(TokenStorageInterface $tokenStorage, RequestStack $requestStack)",
            constructor,
        )
        .method("deleteUser(GenericEvent $event): void", delete_user)
        .method(
            "private isTryingToDeleteLoggedInUser(UserInterface $user): bool",
            is_trying_to_delete_logged_in_user,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("tokenStorage", args[0].clone())?;
    this.set("requestStack", args[1].clone())?;
    Ok(Value::Null)
}

/// `deleteUser()`.
fn delete_user(this: &Value, args: &[Value]) -> Outcome {
    let event = &args[0];
    let user = event.call("getSubject", &[])?;
    assert::is_instance_of(&[
        &user,
        &Value::from(r"Sylius\Component\User\Model\UserInterface"),
    ])?;
    if this
        .call("isTryingToDeleteLoggedInUser", &[&user])?
        .is_truthy()
    {
        event.call("stopPropagation", &[])?;
        event.call("setErrorCode", &[&Value::from(422)])?;
        event.call(
            "setMessage",
            &[&Value::from("Cannot remove currently logged in user.")],
        )?;
        let session = this.get("requestStack")?.call("getSession", &[])?;
        let flash_bag = session.call("getBag", &[&Value::from("flashes")])?;
        flash_bag.call(
            "add",
            &[
                &Value::from("error"),
                &Value::from("Cannot remove currently logged in user."),
            ],
        )?;
    }
    Ok(Value::Null)
}

/// `isTryingToDeleteLoggedInUser()`.
fn is_trying_to_delete_logged_in_user(this: &Value, args: &[Value]) -> Outcome {
    let user = &args[0];
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if !token.is_truthy() {
        return Ok(Value::from(false));
    }
    let logged_user = token.call("getUser", &[])?;
    if logged_user.is_null() {
        return Ok(Value::from(false));
    }
    assert::is_instance_of(&[
        &logged_user,
        &Value::from(r"Sylius\Resource\Model\ResourceInterface"),
    ])?;
    Ok(Value::from(
        same(&logged_user.call("getId", &[])?, &user.call("getId", &[])?)
            && same(
                &logged_user.call("getRoles", &[])?,
                &user.call("getRoles", &[])?,
            ),
    ))
}
