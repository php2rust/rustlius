//! `LegacyNamespacedTemplateLocator`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Locator/LegacyNamespacedTemplateLocator.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Locator\LegacyNamespacedTemplateLocator";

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
        .method(
            "private assertResourcePathIsValid(string $template): void",
            assert_resource_path_is_valid,
        )
        .method(
            "private getBundleOrPluginName(string $twigNamespace): string",
            get_bundle_or_plugin_name,
        )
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
            &Value::from(r"Sylius\Bundle\ThemeBundle\Twig\Locator\LegacyNamespacedTemplateLocator"),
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
    this.call("assertResourcePathIsValid", &[template])?;
    let twig_namespace = php::substr(&[
        template,
        &Value::from(1),
        &ops::sub(
            &php::intval(&php::strpos(&[template, &Value::from("/")])?),
            &Value::from(1),
        )?,
    ])?;
    let resource_name = php::substr(&[
        template,
        &ops::add(
            &php::intval(&php::strpos(&[template, &Value::from("/")])?),
            &Value::from(1),
        )?,
    ])?;
    let path = php::sprintf(&[
        &Value::from("%s/%s/views/%s"),
        &theme.call("getPath", &[])?,
        &this.call("getBundleOrPluginName", &[&twig_namespace])?,
        &resource_name,
    ])?;
    if this
        .get("filesystem")?
        .call("exists", &[&path])?
        .is_truthy()
    {
        return Ok(path);
    }
    Err(php::exception(
        r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException",
        &[template, &Value::from(php_array![theme.clone()])],
    )?)
}

/// `supports()`.
fn supports(_: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    Ok(Value::from(
        same(
            &php::strpos(&[template, &Value::from("@")])?,
            &Value::from(0),
        ) && same(
            &php::strpos(&[template, &Value::from("Resources/views/")])?,
            &Value::from(false),
        ),
    ))
}

/// `assertResourcePathIsValid()`.
fn assert_resource_path_is_valid(_: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    if !same(
        &php::strpos(&[template, &Value::from("..")])?,
        &Value::from(false),
    ) {
        return Err(php::exception(
            "InvalidArgumentException",
            &[&php::sprintf(&[
                &Value::from("File name \"%s\" contains invalid characters (..)."),
                template,
            ])?],
        )?);
    }
    Ok(Value::Null)
}

/// `getBundleOrPluginName()`.
fn get_bundle_or_plugin_name(_: &Value, args: &[Value]) -> Outcome {
    let twig_namespace = &args[0];
    if same(
        &php::substr(&[twig_namespace, &Value::from(-6)])?,
        &Value::from("Plugin"),
    ) {
        return Ok(twig_namespace.clone());
    }
    php::concat(&[twig_namespace, &Value::from("Bundle")])
}
