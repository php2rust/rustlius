//! `ThemeNameChoiceType`.
//!
//! Upstream: sylius/theme-bundle src/Form/Type/ThemeNameChoiceType.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Form\Type\ThemeNameChoiceType";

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
            Ok("sylius_theme_name_choice".into())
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
    let choices = php::lazy_option(move |_| {
        let themes = this.get("themeRepository")?.call("findAll", &[])?;
        let mut choices = Value::from(PhpArray::new());
        for (_, theme) in themes.pairs()? {
            let name = theme.call("getName", &[])?;
            php::assign(&mut choices, &[Some(title(&theme)?)], name)?;
        }
        Ok(choices)
    });
    args[0].call("setDefaults", &[&php_array!["choices" => choices].into()])?;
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
