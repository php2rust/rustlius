//! `LegacyApplicationTemplateLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/LegacyApplicationTemplateLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\LegacyApplicationTemplateLocator";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateLocatorInterface"])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Model\ThemeInterface",
            r"Symfony\Component\Filesystem\Filesystem",
        ])
        .property("private Filesystem $filesystem")
        .method("__construct(Filesystem $filesystem)", constructor)
        .method(
            "locate(string $template, ThemeInterface $theme): string",
            locate,
        )
        .method("supports(string $template): bool", supports)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let filesystem = &args[0];
    php::trigger_error(&[
        &php::sprintf(&[
            &Value::from(
                "\"%s\" is deprecated since Sylius/ThemeBundle 2.0 and will be removed in \
                 3.0.",
            ),
            &Value::from(
                r"Sylius\Bundle\ThemeBundle\Twig\Locator\LegacyApplicationTemplateLocator",
            ),
        ])?,
        &Value::from(16384),
    ])?;
    this.set("filesystem", filesystem.clone())?;
    Ok(Value::Null)
}

/// `locate()`.
fn locate(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let theme = &args[1];
    let views_directory = php::sprintf(&[&Value::from("%s/views"), &theme.call("getPath", &[])?])?;
    let path = call_static(
        r"Symfony\Component\Filesystem\Path",
        "canonicalize",
        &[&php::sprintf(&[
            &Value::from("%s/%s"),
            &views_directory,
            &php::str_replace(&[&Value::from(r"\"), &Value::from("/"), template])?,
        ])?],
    )?;
    if !call_static(
        r"Symfony\Component\Filesystem\Path",
        "isBasePath",
        &[&views_directory, &path],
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
