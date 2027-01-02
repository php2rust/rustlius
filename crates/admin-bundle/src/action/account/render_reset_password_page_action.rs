//! `RenderResetPasswordPageAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account/RenderResetPasswordPageAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\Account\RenderResetPasswordPageAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Component\User\Repository\UserRepositoryInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private UserRepositoryInterface $userRepository")
        .property("private FormFactoryInterface $formFactory")
        .property("private RequestStack $requestStack")
        .property("private RouterInterface $router")
        .property("private Environment $twig")
        .property("private string $tokenTtl")
        .method(
            "__construct(\
                 UserRepositoryInterface $userRepository, FormFactoryInterface $formFactory, \
                 RequestStack $requestStack, RouterInterface $router, Environment $twig, string \
                 $tokenTtl)",
            constructor,
        )
        .method(
            "__invoke(Request $request, string $token): Response",
            invoke,
        )
        .method(
            "private handleExpiredPasswordRequest(Request $request): RedirectResponse",
            handle_expired_password_request,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("userRepository", args[0].clone())?;
    this.set("formFactory", args[1].clone())?;
    this.set("requestStack", args[2].clone())?;
    this.set("router", args[3].clone())?;
    this.set("twig", args[4].clone())?;
    this.set("tokenTtl", args[5].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = &args[1];
    let admin = this.get("userRepository")?.call(
        "findOneBy",
        &[&Value::from(
            php_array!["passwordResetToken" => token.clone()],
        )],
    )?;
    if admin.is_null() {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this
                .get("router")?
                .call("generate", &[&Value::from("sylius_admin_login")])?],
        );
    }
    let lifetime = construct("DateInterval", &[&this.get("tokenTtl")?])?;
    if !admin
        .call("isPasswordRequestNonExpired", &[&lifetime])?
        .is_truthy()
    {
        return this.call("handleExpiredPasswordRequest", &[request]);
    }
    let form = this.get("formFactory")?.call(
        "create",
        &[&Value::from(
            r"Sylius\Bundle\AdminBundle\Form\Type\ResetPasswordType",
        )],
    )?;
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this.get("twig")?.call(
            "render",
            &[
                &Value::from("@SyliusAdmin/security/reset_password.html.twig"),
                &Value::from(php_array!["form" => form.call("createView", &[])?]),
            ],
        )?],
    )
}

/// `handleExpiredPasswordRequest()`.
fn handle_expired_password_request(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    call_static(
        r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
        "getFlashBag",
        &[&this.get("requestStack")?],
    )?
    .call(
        "add",
        &[
            &Value::from("error"),
            &Value::from("sylius.admin.password_reset.token_expired"),
        ],
    )?;
    let attributes = request.get("attributes")?.call(
        "get",
        &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
    )?;
    let redirect = match attributes.item(&Value::from("redirect"))? {
        Value::Null => "sylius_admin_login".into(),
        value => value,
    };
    if php::is_array(&[&redirect])?.is_truthy() {
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this.get("router")?.call(
                "generate",
                &[
                    &match redirect.item(&Value::from("route"))? {
                        Value::Null => "sylius_admin_login".into(),
                        value => value,
                    },
                    &match redirect.item(&Value::from("params"))? {
                        Value::Null => Value::from(PhpArray::new()),
                        value => value,
                    },
                ],
            )?],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\RedirectResponse",
        &[&this.get("router")?.call("generate", &[&redirect])?],
    )
}
