//! `RequestPasswordResetAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account/RequestPasswordResetAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\AdminBundle\Action\Account\RequestPasswordResetAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Request",
            r"Symfony\Component\HttpFoundation\RequestStack",
            r"Symfony\Component\HttpFoundation\Response",
            r"Symfony\Component\Messenger\MessageBusInterface",
            r"Symfony\Component\Routing\RouterInterface",
            r"Twig\Environment",
        ])
        .property("private FormFactoryInterface $formFactory")
        .property("private MessageBusInterface $messageBus")
        .property("private RequestStack $requestStack")
        .property("private RouterInterface $router")
        .property("private Environment $twig")
        .method(
            "__construct(\
                 FormFactoryInterface $formFactory, MessageBusInterface $messageBus, \
                 RequestStack $requestStack, RouterInterface $router, Environment $twig)",
            constructor,
        )
        .method("__invoke(Request $request): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formFactory", args[0].clone())?;
    this.set("messageBus", args[1].clone())?;
    this.set("requestStack", args[2].clone())?;
    this.set("router", args[3].clone())?;
    this.set("twig", args[4].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, args: &[Value]) -> Outcome {
    let request = &args[0];
    let form = this.get("formFactory")?.call(
        "create",
        &[&Value::from(
            r"Sylius\Bundle\AdminBundle\Form\RequestPasswordResetType",
        )],
    )?;
    form.call("handleRequest", &[request])?;
    if form.call("isSubmitted", &[])?.is_truthy() && form.call("isValid", &[])?.is_truthy() {
        let form_data = form.call("getData", &[])?;
        let request_password_reset_message = construct(
            r"Sylius\Bundle\CoreBundle\Command\Admin\Account\RequestResetPasswordEmail",
            &[&form_data.call("getEmail", &[])?],
        )?;
        this.get("messageBus")?
            .call("dispatch", &[&request_password_reset_message])?;
        call_static(
            r"Sylius\Bundle\CoreBundle\Provider\FlashBagProvider",
            "getFlashBag",
            &[&this.get("requestStack")?],
        )?
        .call(
            "add",
            &[
                &Value::from("success"),
                &Value::from("sylius.admin.request_reset_password.success"),
            ],
        )?;
        let options = request.get("attributes")?.call(
            "get",
            &[&Value::from("_sylius"), &Value::from(PhpArray::new())],
        )?;
        let redirect_route = match options.item(&Value::from("redirect"))? {
            Value::Null => "sylius_admin_login".into(),
            value => value,
        };
        if php::is_array(&[&redirect_route])?.is_truthy() {
            return construct(
                r"Symfony\Component\HttpFoundation\RedirectResponse",
                &[&this.get("router")?.call(
                    "generate",
                    &[
                        &match redirect_route.item(&Value::from("route"))? {
                            Value::Null => "sylius_admin_login".into(),
                            value => value,
                        },
                        &match redirect_route.item(&Value::from("params"))? {
                            Value::Null => Value::from(PhpArray::new()),
                            value => value,
                        },
                    ],
                )?],
            );
        }
        return construct(
            r"Symfony\Component\HttpFoundation\RedirectResponse",
            &[&this.get("router")?.call("generate", &[&redirect_route])?],
        );
    }
    construct(
        r"Symfony\Component\HttpFoundation\Response",
        &[&this.get("twig")?.call(
            "render",
            &[
                &Value::from("@SyliusAdmin/security/request_password_reset.html.twig"),
                &Value::from(php_array!["form" => form.call("createView", &[])?]),
            ],
        )?],
    )
}
