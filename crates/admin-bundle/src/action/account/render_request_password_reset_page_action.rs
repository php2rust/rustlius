//! `RenderRequestPasswordResetPageAction`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/AdminBundle/Action/Account/RenderRequestPasswordResetPageAction.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\AdminBundle\Action\Account\RenderRequestPasswordResetPageAction";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .import(&[
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\HttpFoundation\Response",
            r"Twig\Environment",
        ])
        .property("private Environment $twig")
        .property("private FormFactoryInterface $formFactory")
        .method(
            "__construct(Environment $twig, FormFactoryInterface $formFactory)",
            constructor,
        )
        .method("__invoke(): Response", invoke)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("twig", args[0].clone())?;
    this.set("formFactory", args[1].clone())?;
    Ok(Value::Null)
}

/// `__invoke()`.
fn invoke(this: &Value, _: &[Value]) -> Outcome {
    let form = this.get("formFactory")?.call(
        "create",
        &[&Value::from(
            r"Sylius\Bundle\AdminBundle\Form\RequestPasswordResetType",
        )],
    )?;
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
