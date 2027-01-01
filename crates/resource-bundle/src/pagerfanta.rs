//! The bridge from the configuration `white_october_pagerfanta` to
//! `babdev_pagerfanta`.
//!
//! Upstream: sylius/resource-bundle src/Bundle/DependencyInjection/PagerfantaExtension.php,
//! src/Bundle/DependencyInjection/PagerfantaConfiguration.php,
//! src/Bundle/DependencyInjection/Compiler/PagerfantaBridgePass.php

use include_dir::Dir;
use package_bundle::{Package, PackageExtension, Services};
use php2rs_compatibility_tools::value::PhpArray;
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

/// The class of [`process`].
pub const PASS: &str =
    "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\Compiler\\PagerfantaBridgePass";

const ALIAS: &str = "white_october_pagerfanta";
const VIEW_FACTORY: &str = "pagerfanta.view_factory";
const VIEW_FACTORY_CLASS: &str = "white_october_pagerfanta.view_factory.class";
const TO_HTTP_NOT_FOUND: &str = "to_http_not_found";

/// The extension `white_october_pagerfanta`.
#[derive(Debug)]
pub struct Bridge;

static NO_FILES: Dir<'static> = Dir::new("", &[]);

impl Package for Bridge {
    const CLASS: &'static str = "";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\ResourceBundle\\DependencyInjection\\PagerfantaExtension";
    const PATH: &'static str = "";
    const FILES: &'static Dir<'static> = &NO_FILES;
    const ALIAS: Option<&'static str> = Some(ALIAS);

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node();
        root.set_deprecated(
            "sylius/resource-bundle",
            "1.7",
            "The \"%node%\" configuration node is deprecated, migrate your configuration to the \"babdev_pagerfanta\" configuration node.",
        );
        let children = root.children();
        let strategy = children
            .array_node("exceptions_strategy", None)?
            .add_defaults_if_not_set()
            .children();
        for name in ["out_of_range_page", "not_valid_current_page"] {
            strategy
                .scalar_node(name)?
                .default_value(TO_HTTP_NOT_FOUND)?;
        }
        children
            .scalar_node("default_view")?
            .default_value("default")?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        services.container().set_parameter(
            "white_october_pagerfanta.default_view",
            config::get(config, "default_view").clone(),
        )
    }

    fn prepend(services: &Services<'_>) -> Option<Result<()>> {
        let container = &mut services.container();
        let configs = container.get_extension_config(ALIAS);
        Some(
            PackageExtension::<Self>::new()
                .process(&configs)
                .map(|config| {
                    container.prepend_extension_config("babdev_pagerfanta", config);
                }),
        )
    }
}

/// `PagerfantaBridgePass::process()`.
pub fn process(container: &mut ContainerBuilder) -> Result<()> {
    if container.has_parameter(VIEW_FACTORY_CLASS) && container.has_definition(VIEW_FACTORY) {
        let class = config::string(&container.get_parameter(VIEW_FACTORY_CLASS)?);
        container
            .get_definition(VIEW_FACTORY)?
            .set_class(Some(&class));
    }
    for (alias, id) in [
        ("twig.extension.pagerfanta", "pagerfanta.twig_extension"),
        ("white_october_pagerfanta.view_factory", VIEW_FACTORY),
    ] {
        if container.has_definition(id) {
            container.set_alias(alias, id)?.set_deprecated(
                "sylius/resource-bundle",
                "1.8",
                &format!("The \"%alias_id%\" service alias is deprecated since Sylius 1.8, use the \"{id}\" service ID instead."),
            )?;
        }
    }
    Ok(())
}
