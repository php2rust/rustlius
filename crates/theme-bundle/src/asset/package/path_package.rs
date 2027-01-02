//! `PathPackage`.
//!
//! Upstream: sylius/theme-bundle/src/Asset/Package/PathPackage.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Asset\Package\PathPackage";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Symfony\Component\Asset\PathPackage")
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Asset\PathResolverInterface",
            r"Sylius\Bundle\ThemeBundle\Context\ThemeContextInterface",
            r"Symfony\Component\Asset\Context\ContextInterface",
            r"Symfony\Component\Asset\VersionStrategy\VersionStrategyInterface",
        ])
        .property("protected ThemeContextInterface $themeContext")
        .property("protected PathResolverInterface $pathResolver")
        .method(
            "__construct(\
                 string $basePath, VersionStrategyInterface $versionStrategy, \
                 ThemeContextInterface $themeContext, PathResolverInterface $pathResolver, \
                 ?ContextInterface $context = null)",
            constructor,
        )
        .method("getUrl($path): string", get_url)
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let base_path = &args[0];
    let version_strategy = &args[1];
    let theme_context = &args[2];
    let path_resolver = &args[3];
    let context = &args[4];
    this.call_of(
        r"Symfony\Component\Asset\PathPackage",
        "__construct",
        &[base_path, version_strategy, context],
    )?;
    this.set("themeContext", theme_context.clone())?;
    this.set("pathResolver", path_resolver.clone())?;
    Ok(Value::Null)
}

/// `getUrl()`.
fn get_url(this: &Value, args: &[Value]) -> Outcome {
    let mut path = args[0].clone();
    if this.call("isAbsoluteUrl", &[&path])?.is_truthy() {
        return Ok(path);
    }
    let theme = this.get("themeContext")?.call("getTheme", &[])?;
    if !theme.is_null() {
        path = this
            .get("pathResolver")?
            .call("resolve", &[&path, &this.call("getBasePath", &[])?, &theme])?;
    }
    let versioned_path = this
        .call("getVersionStrategy", &[])?
        .call("applyVersion", &[&path])?;
    if this.call("isAbsoluteUrl", &[&versioned_path])?.is_truthy()
        || (versioned_path.is_truthy()
            && same(&Value::from("/"), &versioned_path.item(&Value::from(0))?))
    {
        return Ok(versioned_path);
    }
    php::concat(&[
        &this.call("getBasePath", &[])?,
        &php::ltrim(&[&versioned_path, &Value::from("/")])?,
    ])
}
