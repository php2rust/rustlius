//! `ComponentTemplateFinder`.
//!
//! Upstream: sylius/twig-extra/src/Twig/Ux/ComponentTemplateFinder.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Sylius\TwigExtra\Twig\Ux\ComponentTemplateFinder";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .implements(&[r"Symfony\UX\TwigComponent\ComponentTemplateFinderInterface"])
        .import(&[
            r"Symfony\UX\TwigComponent\ComponentTemplateFinderInterface",
            r"Twig\Loader\LoaderInterface",
        ])
        .property("private readonly ComponentTemplateFinderInterface $decorated")
        .property("private readonly LoaderInterface $loader")
        .property("private readonly array $anonymousComponentTemplatePrefixes")
        .method(
            "__construct(\
                 ComponentTemplateFinderInterface $decorated, LoaderInterface $loader, array \
                 $anonymousComponentTemplatePrefixes)",
            constructor,
        )
        .method(
            "findAnonymousComponentTemplate(string $name): ?string",
            find_anonymous_component_template,
        )
        .method(
            "private getTemplatePath(\
                 string $name, string $prefixName, string $prefixTemplatePath): ?string",
            get_template_path,
        )
        .method(
            "private normalizeName(string $name, string $prefixName): string",
            normalize_name,
        )
        .register();
}

/// `__construct()`.
fn constructor(this: &Value, args: &[Value]) -> Outcome {
    this.set("decorated", args[0].clone())?;
    this.set("loader", args[1].clone())?;
    this.set("anonymousComponentTemplatePrefixes", args[2].clone())?;
    Ok(Value::Null)
}

/// `findAnonymousComponentTemplate()`.
fn find_anonymous_component_template(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    for (mut prefix_name, prefix_template_path) in
        this.get("anonymousComponentTemplatePrefixes")?.pairs()?
    {
        prefix_name = php::sprintf(&[&Value::from("%s:"), &prefix_name])?;
        if php::str_starts_with(&[name, &prefix_name])?.is_truthy() {
            return this.call(
                "getTemplatePath",
                &[name, &prefix_name, &prefix_template_path],
            );
        }
    }
    this.get("decorated")?
        .call("findAnonymousComponentTemplate", &[name])
}

/// `getTemplatePath()`.
fn get_template_path(this: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let prefix_name = &args[1];
    let prefix_template_path = &args[2];
    let template_path = php::sprintf(&[
        &Value::from("%s/%s.html.twig"),
        prefix_template_path,
        &this.call("normalizeName", &[name, prefix_name])?,
    ])?;
    if this
        .get("loader")?
        .call("exists", &[&template_path])?
        .is_truthy()
    {
        return Ok(template_path);
    }
    Ok(Value::Null)
}

/// `normalizeName()`.
fn normalize_name(_: &Value, args: &[Value]) -> Outcome {
    let name = &args[0];
    let prefix_name = &args[1];
    php::str_replace(&[
        &Value::from(":"),
        &Value::from("/"),
        &php::str_replace(&[prefix_name, &Value::from(""), name])?,
    ])
}
