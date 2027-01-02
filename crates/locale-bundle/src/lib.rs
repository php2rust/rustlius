//! Port of sylius/locale-bundle: the languages of the shop.
//!
//! Upstream: sylius/locale-bundle

pub mod checker;
mod constants;
pub mod context;
pub mod doctrine;
pub mod form;
pub mod listener;
mod resources;
pub mod twig;

use include_dir::{Dir, include_dir};
use package_bundle::autoconfiguration::{TagValue, tag_attribute};
use package_bundle::pass::add_passes;
use package_bundle::{Package, Services};
use php2rs_compatibility_tools::value::PhpArray;
use resource_bundle::compiler::add_to_composite;
use resource_bundle::extension::register_resources;
use resource_bundle::mapping::add_mapping_pass;
use resource_bundle::resource_node::{add_driver, add_resources_section};
use symfony_config::definition::builder::TreeBuilder;
use symfony_dependency_injection::bundle_support::config;
use symfony_dependency_injection::container_builder::ContainerBuilder;
use symfony_dependency_injection::exception::Result;

use crate::resources::RESOURCES;

const ALIAS: &str = "sylius_locale";

/// The bundle of sylius/locale-bundle.
#[derive(Debug)]
pub struct SyliusLocaleBundle;

static FILES: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/bundle");

impl Package for SyliusLocaleBundle {
    const CLASS: &'static str = "Sylius\\Bundle\\LocaleBundle\\SyliusLocaleBundle";
    const EXTENSION: &'static str =
        "Sylius\\Bundle\\LocaleBundle\\DependencyInjection\\SyliusLocaleExtension";
    const PATH: &'static str = "sylius/sylius/src/Sylius/Bundle/LocaleBundle";
    const FILES: &'static Dir<'static> = &FILES;

    fn declare() {
        constants::declare();
        form::declare();
        twig::declare();
        listener::declare();
        checker::declare();
        doctrine::declare();
        context::declare();
    }

    fn build(container: &mut ContainerBuilder) -> Result<()> {
        add_mapping_pass::<Self>(container, ALIAS, "Sylius\\Component\\Locale\\Model")?;
        add_passes(
            container,
            &[(
                "Sylius\\Bundle\\LocaleBundle\\DependencyInjection\\Compiler\\CompositeLocaleContextPass",
                register_contexts,
            )],
        )?;
        Ok(())
    }

    fn configuration() -> std::result::Result<TreeBuilder, symfony_config::Error> {
        let tree = TreeBuilder::new(ALIAS)?;
        let root = tree.get_root_node().children();
        add_driver(&root)?;
        root.scalar_node("locale")?
            .default_value("en")?
            .cannot_be_empty()?;
        add_resources_section(&root, &RESOURCES)?;
        Ok(tree)
    }

    fn load(config: &PhpArray, services: &Services<'_>) -> Result<()> {
        register_resources(
            ALIAS,
            "sylius",
            config,
            &config::array(config, "resources"),
            &mut services.container(),
        )?;
        services.load("services")?;
        services.container().set_parameter(
            "sylius_locale.locale",
            config::get(config, "locale").clone(),
        )?;
        services
            .container()
            .find_definition("sylius.repository.locale")?
            .set_lazy(true);
        autoconfigure(&mut services.container());
        Ok(())
    }
}

/// The tag of each attribute of a service.
fn autoconfigure(container: &mut ContainerBuilder) {
    tag_attribute(
        container,
        "Sylius\\Bundle\\LocaleBundle\\Attribute\\AsLocaleContext",
        "sylius.context.locale",
        vec![TagValue::new("priority", 0, 0)],
    );
}

/// The services that find the language, by priority.
fn register_contexts(container: &mut ContainerBuilder) -> Result<()> {
    add_to_composite(
        container,
        "sylius.context.locale",
        "sylius.context.locale.composite",
        "sylius.context.locale",
        "addContext",
    )
}
