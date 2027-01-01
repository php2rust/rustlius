//! `ApplicationTemplateLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/ApplicationTemplateLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\ApplicationTemplateLocator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateLocatorInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            r"Symfony\Component\Filesystem\Filesystem",
        ])
        .property("private Filesystem $filesystem")
        .setter("__construct(Filesystem $filesystem)", "filesystem")
        .method(
            "locate(string $template, ThemeInterface $theme): string",
            locate,
        )
        .method("supports(string $template): bool", supports)
        .register();
}

/// `locate()`.
fn locate(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let theme = &args[1];
    let templates_directory =
        php::sprintf(&[&Value::from("%s/templates"), &theme.call("getPath", &[])?])?;
    let path = call_static(
        r"Symfony\Component\Filesystem\Path",
        "canonicalize",
        &[&php::sprintf(&[
            &Value::from("%s/%s"),
            &templates_directory,
            &php::str_replace(&[&Value::from(r"\"), &Value::from("/"), template])?,
        ])?],
    )?;
    if !call_static(
        r"Symfony\Component\Filesystem\Path",
        "isBasePath",
        &[&templates_directory, &path],
    )?
    .is_truthy()
        || !this
            .get("filesystem")?
            .call("exists", &[&path])?
            .is_truthy()
    {
        return Err(php::exception(
            r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException",
            &[template, &Value::from(php_array![theme.clone()])],
        )?);
    }
    Ok(path)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    Ok(Value::from(!same(
        &php::strpos(&[template, &Value::from("@")])?,
        &Value::from(0),
    )))
}
