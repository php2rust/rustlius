//! `ThemedTemplateLoader`.
//!
//! Upstream: sylius/theme-bundle/src/Twig/Loader/ThemedTemplateLoader.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\Bundle\ThemeBundle\Twig\Loader\ThemedTemplateLoader";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[
            r"Sylius\Bundle\ThemeBundle\Twig\Loader\LoaderInterface",
            r"Twig\Loader\LoaderInterface",
        ])
        .import(&[
            r"Sylius\Bundle\ThemeBundle\Context\ThemeContextInterface",
            r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateLocatorInterface",
            r"Twig\Source",
        ])
        .property(r"private \Twig\Loader\LoaderInterface $decoratedLoader")
        .property("private TemplateLocatorInterface $templateLocator")
        .property("private ThemeContextInterface $themeContext")
        .method(
            "__construct(\
                 \\Twig\\Loader\\LoaderInterface $decoratedLoader, TemplateLocatorInterface \
                 $templateLocator, ThemeContextInterface $themeContext)",
            constructor,
        )
        .method("getSourceContext($name): Source", get_source_context)
        .method("getCacheKey($name): string", get_cache_key)
        .method("isFresh($name, $time): bool", is_fresh)
        .method("exists($name): bool", exists)
        .method(
            "private locateTemplate(string $template): string",
            locate_template,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    let decorated_loader = &args[0];
    let template_locator = &args[1];
    let theme_context = &args[2];
    this.set("decoratedLoader", decorated_loader.clone())?;
    this.set("templateLocator", template_locator.clone())?;
    this.set("themeContext", theme_context.clone())?;
    Ok(Value::Null)
}

/// `getSourceContext()`.
fn get_source_context(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    match php::attempt(|| {
        let path = this.call("locateTemplate", &[name])?;
        construct(
            r"Twig\Source",
            &[
                &php::strval(&php::file_get_contents(&[&path])?)?,
                &php::strval(name)?,
                &path,
            ],
        )
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
            ) =>
        {
            return this
                .get("decoratedLoader")?
                .call("getSourceContext", &[name]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `getCacheKey()`.
fn get_cache_key(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    match php::attempt(|| this.call("locateTemplate", &[name])) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
            ) =>
        {
            return this.get("decoratedLoader")?.call("getCacheKey", &[name]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `isFresh()`.
fn is_fresh(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let time = &args[1];
    match php::attempt(|| {
        Ok(Value::from(!ops::less(
            time,
            &php::filemtime(&[&this.call("locateTemplate", &[name])?])?,
        )))
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
            ) =>
        {
            return this.get("decoratedLoader")?.call("isFresh", &[name, time]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `exists()`.
fn exists(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    match php::attempt(|| {
        Ok(Value::from(!same(
            &php::filemtime(&[&this.call("locateTemplate", &[name])?])?,
            &Value::from(false),
        )))
    }) {
        Ok(value) => return Ok(value),
        Err(thrown)
            if php::is_thrown(
                &thrown,
                &[r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException"],
            ) =>
        {
            return this.get("decoratedLoader")?.call("exists", &[name]);
        }
        Err(thrown) => return Err(thrown),
    }
}

/// `locateTemplate()`.
fn locate_template(this: &Value, args: &[Value]) -> Outcome {
    let template = &args[0];
    let theme = this.get("themeContext")?.call("getTheme", &[])?;
    if theme.is_null() {
        return Err(php::exception(
            r"Sylius\Bundle\ThemeBundle\Twig\Locator\TemplateNotFoundException",
            &[template, &Value::from(PhpArray::new())],
        )?);
    }
    this.get("templateLocator")?
        .call("locate", &[template, &theme])
}
