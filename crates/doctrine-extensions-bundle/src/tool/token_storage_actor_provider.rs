//! `TokenStorageActorProvider`.
//!
//! Upstream: stof/doctrine-extensions-bundle/src/Tool/TokenStorageActorProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Stof\DoctrineExtensionsBundle\Tool\TokenStorageActorProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Gedmo\Tool\ActorProviderInterface"])
        .import(&[
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
            r"Symfony\Component\Security\Core\Authorization\AuthorizationCheckerInterface",
            r"Symfony\Component\Security\Core\User\UserInterface",
        ])
        .property("private ?TokenStorageInterface $tokenStorage")
        .property("private ?AuthorizationCheckerInterface $authorizationChecker")
        .method(
            "__construct(\
                 ?TokenStorageInterface $tokenStorage = null, ?AuthorizationCheckerInterface \
                 $authorizationChecker = null)",
            constructor,
        )
        .method("getActor(): ?UserInterface", get_actor)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let token_storage = &args[0];
    let authorization_checker = &args[1];
    this.set("tokenStorage", token_storage.clone())?;
    this.set("authorizationChecker", authorization_checker.clone())?;
    Ok(Value::Null)
}

/// `getActor()`.
fn get_actor(this: &Value, _: &[Value]) -> Outcome {
    if this.get("tokenStorage")?.is_null() || this.get("authorizationChecker")?.is_null() {
        return Ok(Value::Null);
    }
    let token = this.get("tokenStorage")?.call("getToken", &[])?;
    if token.is_null()
        || !this
            .get("authorizationChecker")?
            .call("isGranted", &[&Value::from("IS_AUTHENTICATED_REMEMBERED")])?
            .is_truthy()
    {
        return Ok(Value::Null);
    }
    token.call("getUser", &[])
}
