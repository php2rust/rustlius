//! `AdminUserType`.
//!
//! Upstream: sylius/sylius src/Sylius/Bundle/CoreBundle/Form/Type/User/AdminUserType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\CoreBundle\Form\Type\User\AdminUserType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Sylius\Bundle\UserBundle\Form\Type\UserType")
        .import(&[r"Symfony\Component\Form\FormBuilderInterface"])
        .property("private ?string $fallbackLocale")
        .method(
            "__construct(\
                 string $dataClass, array $validationGroups = [], ?string $fallbackLocale = \
                 null)",
            constructor,
        )
        .method(
            "buildForm(FormBuilderInterface $builder, array $options): void",
            build_form,
        )
        .method("getBlockPrefix(): string", get_block_prefix)
        .method(
            "private provideLocaleCodeOptions(): array",
            provide_locale_code_options,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("fallbackLocale", args[2].clone())?;
    let data_class = &args[0];
    let validation_groups = &args[1];
    this.call_of(
        r"Sylius\Bundle\UserBundle\Form\Type\UserType",
        "__construct",
        &[data_class, validation_groups],
    )?;
    Ok(Value::Null)
}

/// `buildForm()`.
fn build_form(this: &Value, args: &[Value]) -> Outcome {
    let builder = &args[0];
    let options = &args[1];
    this.call_of(
        r"Sylius\Bundle\UserBundle\Form\Type\UserType",
        "buildForm",
        &[builder, options],
    )?;
    builder.call("add", &[&Value::from("firstName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.user.first_name"])])?.call("add", &[&Value::from("lastName"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\TextType"), &Value::from(php_array!["required" => false, "label" => "sylius.form.user.last_name"])])?.call("add", &[&Value::from("localeCode"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\LocaleType"), &this.call("provideLocaleCodeOptions", &[])?])?.call("add", &[&Value::from("avatar"), &Value::from(r"Sylius\Bundle\CoreBundle\Form\Type\User\AvatarImageType"), &Value::from(php_array!["label" => "sylius.ui.avatar", "required" => false])])?.call("add", &[&Value::from("administrationAccess"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.admin_user.administration_access", "required" => false])])?.call("add", &[&Value::from("apiAccess"), &Value::from(r"Symfony\Component\Form\Extension\Core\Type\CheckboxType"), &Value::from(php_array!["label" => "sylius.form.admin_user.api_access", "required" => false])])?;
    Ok(Value::Null)
}

/// `getBlockPrefix()`.
fn get_block_prefix(_: &Value, _: &[Value]) -> Outcome {
    Ok("sylius_admin_user".into())
}

/// `provideLocaleCodeOptions()`.
fn provide_locale_code_options(this: &Value, _: &[Value]) -> Outcome {
    let mut locale_code_options =
        Value::from(php_array!["label" => "sylius.ui.locale", "placeholder" => Value::Null]);
    if !this.get("fallbackLocale")?.is_null() {
        php::assign(
            &mut locale_code_options,
            &[Some("preferred_choices".into())],
            Value::from(php_array![this.get("fallbackLocale")?]),
        )?;
    }
    Ok(locale_code_options)
}
