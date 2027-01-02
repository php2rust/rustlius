//! `ThemeChoiceType`.
//!
//! Upstream: sylius/theme-bundle src/Form/Type/ThemeChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Form\Type\ThemeChoiceType";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Form\AbstractType")
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Repository\ThemeRepositoryInterface",
            r"Symfony\Component\OptionsResolver\OptionsResolver",
        ])
        .property("private ThemeRepositoryInterface $themeRepository")
        .method(
            "__construct(ThemeRepositoryInterface $themeRepository)",
            constructor,
        )
        .method(
            "configureOptions(OptionsResolver $resolver): void",
            configure_options,
        )
        .method("getParent(): string", |_, _| {
            Ok(r"Symfony\Component\Form\Extension\Core\Type\ChoiceType".into())
        })
        .method("getBlockPrefix(): string", |_, _| {
            Ok("sylius_theme_choice".into())
        })
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("themeRepository", args[0].clone())?;
    Ok(Value::Null)
}

/// `configureOptions()`.
fn configure_options(this: &Value, args: &[Value]) -> Outcome {
    let this = this.clone();
    let choices = php::lazy_option(move |_| this.get("themeRepository")?.call("findAll", &[]));
    let label = php::closure(|args| title(&args[0]));
    let defaults = php_array!["choices" => choices, "choice_label" => label];
    args[0].call("setDefaults", &[&defaults.into()])?;
    Ok(Value::Null)
}

/// The title of a theme, or its name when it has no title.
fn title(theme: &Value) -> Outcome {
    let title = theme.call("getTitle", &[])?;
    if title.is_null() {
        return theme.call("getName", &[]);
    }
    Ok(title)
}
