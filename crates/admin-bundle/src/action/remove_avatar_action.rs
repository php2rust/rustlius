//! `RemoveAvatarAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/RemoveAvatarAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\RemoveAvatarAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\Core\Repository\AvatarImageRepositoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Symfony\Component\Security\Csrf\CsrfTokenManagerInterface",
        ])
        .property("private AvatarImageRepositoryInterface $avatarRepository")
        .property("private RouterInterface $router")
        .property("private ?CsrfTokenManagerInterface $csrfTokenManager")
        .method(
            "__construct(\
                 AvatarImageRepositoryInterface $avatarRepository, RouterInterface $router, \
                 ?CsrfTokenManagerInterface $csrfTokenManager)",
            constructor,
        )
        .method("__invoke(Request $request): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("avatarRepository", args[0].clone())?;
    this.set("router", args[1].clone())?;
    this.set("csrfTokenManager", args[2].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let user_id = request
        .get("attributes")?
        .call("get", &[&Value::from("id"), &Value::from("")])?;
    if this.get("csrfTokenManager")?.is_truthy()
        && !this
            .get("csrfTokenManager")?
            .call(
                "isTokenValid",
                &[&construct(
                    r"Symfony\Component\Security\Csrf\CsrfToken",
                    &[
                        &user_id,
                        &php::strval(
                            &request
                                .get("query")?
                                .call("get", &[&Value::from("_csrf_token"), &Value::from("")])?,
                        )?,
                    ],
                )?],
            )?
            .is_truthy()
    {
        return Err(php::exception(
            r"Symfony\Component\HttpKernel\Exception\HttpException",
            &[&Value::from(403), &Value::from("Invalid csrf token.")],
        )?);
    }
    let avatar = this
        .get("avatarRepository")?
        .call("findOneByOwnerId", &[&user_id])?;
    if !avatar.is_null() {
        this.get("avatarRepository")?.call("remove", &[&avatar])?;
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call(
            "generate",
            &[
                &Value::from("sylius_admin_admin_user_update"),
                &Value::from(php_array!["id" => user_id.clone()]),
            ],
        )?],
    )
}
