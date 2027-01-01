//! `ChangePasswordFormComponent`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/ShopBundle/Twig/Component/Account/ChangePasswordFormComponent.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str =
    r"Sylius\Bundle\ShopBundle\Twig\Component\Account\ChangePasswordFormComponent";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .uses(ux_components::component_with_form::component_with_form)
        .uses(ux_components::default_action::default_action)
        .uses(twig_hooks_bundle::live_component::hookable_live_component::hookable_live_component)
        .uses(ui_bundle::twig::component::template_prop::template_prop)
        .import(&[
            r"Sylius\Bundle\UserBundle\Form\Model\ChangePassword",
            r"Symfony\Component\Form\FormFactoryInterface",
            r"Symfony\Component\Form\FormInterface",
        ])
        .property("?ChangePassword $changePassword = null")
        .property("protected readonly FormFactoryInterface $formFactory")
        .property("protected readonly string $formClass")
        .method(
            "__construct(FormFactoryInterface $formFactory, string $formClass)",
            constructor,
        )
        .method(
            "protected instantiateForm(): FormInterface",
            instantiate_form,
        )
        .attribute("", "AsLiveComponent", &[])
        .attribute("$changePassword", "LiveProp", &[])
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("formFactory", args[0].clone())?;
    this.set("formClass", args[1].clone())?;
    Ok(Value::Null)
}

/// `instantiateForm()`.
fn instantiate_form(this: &Value, _: &[Value]) -> Outcome {
    this.get("formFactory")?.call(
        "create",
        &[&this.get("formClass")?, &this.get("changePassword")?],
    )
}
