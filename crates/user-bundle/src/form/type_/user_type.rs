//! `UserType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/UserBundle/Form/Type/UserType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\UserBundle\Form\Type\UserType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .abstract_class()
        .extends(r"Sylius\Bundle\ResourceBundle\Form\Type\AbstractResourceType")
        .import(&[
            r"Symfony\Component\Form\FormBuilderInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .register();
}

/// `buildForm()`.
fn build_form(_: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    builder
        .call(
            "add",
            &[
                &Value::from("username"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"),
                &Value::from(php_array!["label" => "sylius.form.user.username"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("email"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\EmailType"),
                &Value::from(php_array!["label" => "sylius.form.user.email"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("plainPassword"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\PasswordType"),
                &Value::from(php_array!["label" => "sylius.form.user.password.label"]),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("enabled"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"),
                &Value::from(
                    php_array!["label" => "sylius.form.user.enabled", "required" => false],
                ),
            ],
        )?
        .call(
            "add",
            &[
                &Value::from("verifiedAt"),
                &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"),
                &Value::from(
                    php_array!["label" => "sylius.form.user.verified", "required" => false],
                ),
            ],
        )?;
    builder.call("get", &[&Value::from("verifiedAt")])?.call(
        "addModelTransformer",
        &[
            &construct(
                r"Sylius\Bundle\UserBundle\Form\UserVerifiedAtToBooleanTransformer",
                &[],
            )?,
            &Value::from(true),
        ],
    )?;
    builder.call("addEventListener", &[&Value::from("form.post_set_data"), &php::closure(move |args| { let event = &args[0];
let data = event.call("getData", &[])?;
if data.is_null() {
return Ok(Value::Null);
}
if data.call("isVerified", &[])?.is_truthy() {
event.call("getForm", &[])?.call("add", &[&Value::from("verifiedAt"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.user.verified", "required" => false, "disabled" => true, "data" => true])])?;
}
Ok(Value::Null) })])?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let resolver = &args[0];
    resolver.call("setDefaults", &[&Value::from(php_array!["data_class" => this.get("dataClass")?, "validation_groups" => { let this = this.clone(); php::closure(move |args| { let this = &this; let form = &args[0];
let data = form.call("getData", &[])?;
if data.is_truthy() && !data.call("getId", &[])?.is_truthy() {
this.assign_item("validationGroups", &[None], "sylius_user_create".into())?;
}
this.get("validationGroups")
 }) }])])?;
    Ok(Value::Null)
}
