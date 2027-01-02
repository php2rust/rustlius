//! `ResetPasswordAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account/ResetPasswordAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\Account\ResetPasswordAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Sylius\Bundle\CoreBundle\CommandDispatcher\ResetPasswordDispatcherInterface",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private FormFactoryInterface $formFactory")
        .property("private ResetPasswordDispatcherInterface $resetPasswordDispatcher")
        .property("private RequestStack $requestStack")
        .property("private RouterInterface $router")
        .property("private Environment $twig")
        .method(
            "__construct(\
                 FormFactoryInterface $formFactory, ResetPasswordDispatcherInterface \
                 $resetPasswordDispatcher, RequestStack $requestStack, RouterInterface $router, \
                 Environment $twig)",
            constructor,
        )
        .method(
            "__invoke(Request $request, string $token): Response",
            invoke,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formFactory", args[0].clone())?;
    this.set("resetPasswordDispatcher", args[1].clone())?;
    this.set("requestStack", args[2].clone())?;
    this.set("router", args[3].clone())?;
    this.set("twig", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let token = &args[1];
    let form = this.get("formFactory")?.call(
        "create",
        &[&Value::from(
            r"Sylius\Bundle\AdminBundle\Form\Type\ResetPasswordType",
        )],
    )?;
    form.call("handleRequest", &[request])?;
    if form.call("isSubmitted", &[])?.is_truthy() && form.call("isValid", &[])?.is_truthy() {
        let password_reset = form.call("getData", &[])?;
        this.get("resetPasswordDispatcher")?.call(
            "dispatch",
            &[token, &password_reset.call("getPassword", &[])?],
        )?;
        call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?
        .call(
            "add",
            &[
                &Value::from("success"),
                &Value::from("sylius.admin.password_reset.success"),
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
            );
        }
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this.get("router")?.call("generate", &[&redirect])?],
        );
    }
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
