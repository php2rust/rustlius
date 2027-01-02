//! `LoggedInAdminUserProvider`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Provider/LoggedInAdminUserProvider.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Provider\LoggedInAdminUserProvider";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\AdminBundle\Provider\LoggedInAdminUserProviderInterface"])
        .import(&[
            r"Sylius\Component\Core\Model\AdminUserInterface",
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Bundle\SecurityBundle\Security",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\Security\Core\Authentication\Token\Storage\TokenStorageInterface",
        ])
        .property("private Security $security")
        .property("private TokenStorageInterface $tokenStorage")
        .property("private RequestStack $requestStack")
        .property("private UserRepositoryInterface $adminUserRepository")
        .method(
            "__construct(\
                 Security $security, TokenStorageInterface $tokenStorage, RequestStack \
                 $requestStack, UserRepositoryInterface $adminUserRepository)",
            constructor,
        )
        .method("getUser(): ?AdminUserInterface", get_user)
        .method("hasUser(): bool", has_user)
        .method(
            "private getUserFromTokenStorage(): ?AdminUserInterface",
            get_user_from_token_storage,
        )
        .method(
            "private getUserFromSession(): ?AdminUserInterface",
            get_user_from_session,
        )
        .method(
            "private getSerializedTokenFromSession(): ?string",
            get_serialized_token_from_session,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("security", args[0].clone())?;
    this.set("tokenStorage", args[1].clone())?;
    this.set("requestStack", args[2].clone())?;
    this.set("adminUserRepository", args[3].clone())?;
    Ok(Value::Null)
}

/// `getUser()`.
fn get_user(this: &Value, _: &[Value]) -> Outcome {
    let mut user = this.get("security")?.call("getUser", &[])?;
    if user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Ok(user);
    }
    user = this.call("getUserFromTokenStorage", &[])?;
    if !user.is_null() {
        return Ok(user);
    }
    this.call("getUserFromSession", &[])
}

/// `hasUser()`.
fn has_user(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(
        this.get("security")?
            .call("getUser", &[])?
            .is_a(r"Sylius\Component\Core\Model\AdminUserInterface")
            || !this.call("getUserFromTokenStorage", &[])?.is_null()
            || !this.call("getSerializedTokenFromSession", &[])?.is_null(),
    ))
}

/// `getUserFromTokenStorage()`.
fn get_user_from_token_storage(this: &Value, _: &[Value]) -> Outcome {
    let user = match this.get("tokenStorage")?.call("getToken", &[])? {
        Value::Null => Value::Null,
        object => object.call("getUser", &[])?,
    };
    if user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Ok(user);
    }
    Ok(Value::Null)
}

/// `getUserFromSession()`.
fn get_user_from_session(this: &Value, _: &[Value]) -> Outcome {
    let serialized_token = this.call("getSerializedTokenFromSession", &[])?;
    if serialized_token.is_null() {
        return Ok(Value::Null);
    }
    let token = php::unserialize(&[&serialized_token])?;
    if !token.is_a(r"Symfony\Component\Security\Core\Authentication\Token\TokenInterface") {
        return Ok(Value::Null);
    }
    let user = token.call("getUser", &[])?;
    if !user.is_a(r"Sylius\Component\Core\Model\AdminUserInterface") {
        return Ok(Value::Null);
    }
    this.get("adminUserRepository")?
        .call("find", &[&user.call("getId", &[])?])
}

/// `getSerializedTokenFromSession()`.
fn get_serialized_token_from_session(this: &Value, _: &[Value]) -> Outcome {
    match php::attempt(|| {
        let serialized_token = match this.get("requestStack")?.call("getMainRequest", &[])? {
            Value::Null => Value::Null,
            object => object
                .call("getSession", &[])?
                .call("get", &[&Value::from("_security_admin")])?,
        };
        if !serialized_token.is_null() {
            return Ok(serialized_token);
        }
        this.get("requestStack")?
            .call("getSession", &[])?
            .call("get", &[&Value::from("_security_admin")])
    }) {
        Ok(value) => Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Symfony\Component\HttpFoundation\Exception\SessionNotFoundException"],
            ) =>
        {
            Ok(Value::Null)
        }
        Err(thrown) => Err(thrown),
    }
}
