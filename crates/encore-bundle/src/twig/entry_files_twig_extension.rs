//! `EntryFilesTwigExtension`.
//!
//! Upstream: symfony/webpack-encore-bundle/src/Twig/EntryFilesTwigExtension.php

use php_class::prelude::*;

/// The name of the class.
pub const CLASS: &str = r"Symfony\WebpackEncoreBundle\Twig\EntryFilesTwigExtension";

/// Registers the class.
pub fn declare() {
    Class::new(CLASS)
        .extends(r"Twig\Extension\AbstractExtension")
        .import(&[
            r"Psr\Container\ContainerInterface",
            r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookupInterface",
            r"Symfony\WebpackEncoreBundle\Asset\TagRenderer",
        ])
        .property("private $container")
        .setter("__construct(ContainerInterface $container)", "container")
        .method("getFunctions(): array", get_functions)
        .method(
            "getWebpackJsFiles(string $entryName, string $entrypointName = '_default'): array",
            get_webpack_js_files,
        )
        .method(
            "getWebpackCssFiles(string $entryName, string $entrypointName = '_default'): array",
            get_webpack_css_files,
        )
        .method(
            "renderWebpackScriptTags(\
                 string $entryName, ?string $packageName = null, string $entrypointName = \
                 '_default', array $attributes = []): string",
            render_webpack_script_tags,
        )
        .method(
            "renderWebpackLinkTags(\
                 string $entryName, ?string $packageName = null, string $entrypointName = \
                 '_default', array $attributes = []): string",
            render_webpack_link_tags,
        )
        .method(
            "entryExists(string $entryName, string $entrypointName = '_default'): bool",
            entry_exists,
        )
        .method(
            "private getEntrypointLookup(string $entrypointName): EntrypointLookupInterface",
            get_entrypoint_lookup,
        )
        .method("private getTagRenderer(): TagRenderer", get_tag_renderer)
        .register();
}

/// `getFunctions()`.
fn get_functions(this: &Value, _: &[Value]) -> Outcome {
    Ok(Value::from(php_array![
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("encore_entry_js_files"),
                &Value::from(php_array![this.clone(), "getWebpackJsFiles"])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("encore_entry_css_files"),
                &Value::from(php_array![this.clone(), "getWebpackCssFiles"])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("encore_entry_script_tags"),
                &Value::from(php_array![this.clone(), "renderWebpackScriptTags"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("encore_entry_link_tags"),
                &Value::from(php_array![this.clone(), "renderWebpackLinkTags"]),
                &Value::from(php_array!["is_safe" => Value::from(php_array!["html"])])
            ]
        )?,
        construct(
            r"Twig\TwigFunction",
            &[
                &Value::from("encore_entry_exists"),
                &Value::from(php_array![this.clone(), "entryExists"])
            ]
        )?
    ]))
}

/// `getWebpackJsFiles()`.
fn get_webpack_js_files(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let entrypoint_name = &args[1];
    this.call("getEntrypointLookup", &[entrypoint_name])?
        .call("getJavaScriptFiles", &[entry_name])
}

/// `getWebpackCssFiles()`.
fn get_webpack_css_files(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let entrypoint_name = &args[1];
    this.call("getEntrypointLookup", &[entrypoint_name])?
        .call("getCssFiles", &[entry_name])
}

/// `renderWebpackScriptTags()`.
fn render_webpack_script_tags(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let package_name = &args[1];
    let entrypoint_name = &args[2];
    let attributes = &args[3];
    this.call("getTagRenderer", &[])?.call(
        "renderWebpackScriptTags",
        &[entry_name, package_name, entrypoint_name, attributes],
    )
}

/// `renderWebpackLinkTags()`.
fn render_webpack_link_tags(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let package_name = &args[1];
    let entrypoint_name = &args[2];
    let attributes = &args[3];
    this.call("getTagRenderer", &[])?.call(
        "renderWebpackLinkTags",
        &[entry_name, package_name, entrypoint_name, attributes],
    )
}

/// `entryExists()`.
fn entry_exists(this: &Value, args: &[Value]) -> Outcome {
    let entry_name = &args[0];
    let entrypoint_name = &args[1];
    let entrypoint_lookup = this.call("getEntrypointLookup", &[entrypoint_name])?;
    if !entrypoint_lookup.is_a(r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookup") {
        return Err(php::exception(
            "LogicException",
            &[&php::sprintf(&[
                &Value::from(
                    "Cannot use entryExists() unless the entrypoint lookup is an instance of \
                 \"%s\"",
                ),
                &Value::from(r"Symfony\WebpackEncoreBundle\Asset\EntrypointLookup"),
            ])?],
        )?);
    }
    entrypoint_lookup.call("entryExists", &[entry_name])
}

/// `getEntrypointLookup()`.
fn get_entrypoint_lookup(this: &Value, args: &[Value]) -> Outcome {
    let entrypoint_name = &args[0];
    this.get("container")?
        .call(
            "get",
            &[&Value::from("webpack_encore.entrypoint_lookup_collection")],
        )?
        .call("getEntrypointLookup", &[entrypoint_name])
}

/// `getTagRenderer()`.
fn get_tag_renderer(this: &Value, _: &[Value]) -> Outcome {
    this.get("container")?
        .call("get", &[&Value::from("webpack_encore.tag_renderer")])
}
